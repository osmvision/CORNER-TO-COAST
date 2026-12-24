// Street dice: roll the number or higher and the pot grows; miss and it's gone. The next number and
// its real odds are on show before every choice. See the contract in crates/app/src/play.rs.
//
// The pot is stake x PAYS[rounds]: the engine pays the same table.

export const PAYS = [0, 0.9, 1.8, 3.2, 5.2, 9];

// What the next number can be, round by round.
const RANGE = [[4, 5], [4, 8], [4, 9], [4, 9], [5, 10]];
const WAYS = [0, 0, 1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 1];

/** The real chance that two dice make `n` or more. */
export const odds = (n) => WAYS.slice(n).reduce((a, b) => a + b, 0) / 36;

function rng(seed) {
  let s = (seed >>> 0) ^ 0x9e3779b9;
  return () => {
    s = (s + 0x6d2b79f5) | 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Everything chance decides, fixed by the seed: numbers to beat, dice, and the sore loser. */
export function deal(seed, { level = 'medium', hustler = false } = {}) {
  const r = rng(seed);
  const nudge = level === 'easy' ? -1 : level === 'hard' ? 1 : 0;
  const rounds = RANGE.map(([a, z]) => {
    let n = a + Math.floor(r() * (z - a + 1)) + (r() < 0.4 ? nudge : 0) - (hustler && r() < 0.4 ? 1 : 0);
    n = Math.max(3, Math.min(10, n));
    return { need: n, dice: [1 + Math.floor(r() * 6), 1 + Math.floor(r() * 6)] };
  });
  return { rounds, sore: r() < 0.16 };
}

const T = {
  en: {
    first: 'Roll the number or higher. The pot grows. Miss, and it’s gone.',
    need: 'Roll', plus: 'or higher', odds: '{p} in 100', pot: 'The pot', keep: 'Keep {n}', again: 'Throw again',
    toss: 'Throw', hold: 'Hold to shake, flick to throw', win: 'Pays!', bust: 'Busted', busted: 'You needed {n}.',
    kept: 'You walk away with {n}', sweep: 'Clean sweep!', knife: 'A knife comes out!', grab: 'Grab the pot',
    safe: 'You were faster.', cut: '30% of the pot is gone.', muscle: 'Your muscle puts it away.',
    next: 'Next pot', now: 'Dice show {n}', run: '{n} in a row',
  },
  fr: {
    first: 'Fais le nombre ou plus : le pot grossit. En dessous, tout est perdu.',
    need: 'Fais', plus: 'ou plus', odds: '{p} chances sur 100', pot: 'Le pot', keep: 'Garder {n}', again: 'Relancer',
    toss: 'Lancer', hold: 'Maintiens pour secouer, lance d’un geste', win: 'Ça paie !', bust: 'Perdu', busted: 'Il fallait {n}.',
    kept: 'Tu repars avec {n}', sweep: 'Tout raflé !', knife: 'Un couteau !', grab: 'Attrape le pot',
    safe: 'Trop lent, le couteau !', cut: '30 % du pot s’envole.', muscle: 'Ton gros bras le calme.',
    next: 'Pot suivant', now: 'Les dés font {n}', run: '{n} d’affilée',
  },
};

const CSS = `
.pl-dice-g{position:absolute;inset:0;overflow:hidden;display:grid;grid-template-rows:auto minmax(0,1fr) auto;background:#2a2622;color:var(--paper,#f6f1e3);font-family:var(--body,Georgia,serif);touch-action:none;user-select:none;-webkit-user-select:none;padding:env(safe-area-inset-top,0) 0 env(safe-area-inset-bottom,0)}
.pl-dice-g *{box-sizing:border-box}
.pl-dice-top{z-index:1;display:grid;justify-items:start;gap:0;padding:8px 16px 12px;background:var(--ink,#121110)}
.pl-dice-top small,.pl-dice-need small{font:800 14px/1.1 var(--label,sans-serif);letter-spacing:.06em;text-transform:uppercase}
.pl-dice-pot{font:italic 900 46px/1 var(--display,Georgia,serif);font-variant-numeric:lining-nums tabular-nums;transform-origin:0 80%}
.pl-dice-steps{width:100%;display:flex;gap:6px;margin-top:8px}
.pl-dice-steps i{flex:1;min-width:0;padding:5px 0;text-align:center;font:800 14px/1 var(--label,sans-serif);border:1.5px solid rgba(246,241,227,.35);color:rgba(246,241,227,.75)}
.pl-dice-steps i.on{background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-color:transparent}
.pl-dice-steps i.hot{animation:pl-dice-pop .5s cubic-bezier(.2,1.5,.4,1)}
@keyframes pl-dice-pop{30%{transform:scale(1.22) rotate(-4deg);background:#f0c24b}}
.pl-dice-steps i.next{border-color:#f0c24b;color:#f0c24b}
.pl-dice-st{position:relative;background:linear-gradient(#4a4139 0 44%,#121110 44% 45%,#c9bb99 45%)}
.pl-dice-wall{position:absolute;inset:0 0 55%;opacity:.5;background:repeating-linear-gradient(0deg,#16130f 0 2px,transparent 2px 22px),repeating-linear-gradient(90deg,#16130f 0 2px,transparent 2px 46px)}
.pl-dice-floor{position:absolute;inset:45% 0 0;background:radial-gradient(rgba(18,17,16,.28) 1px,transparent 1.6px) 0 0/9px 9px,linear-gradient(rgba(18,17,16,.34),transparent 40%)}
.pl-dice-crowd{position:absolute;left:0;right:0;bottom:55%;height:44%;display:flex;justify-content:center;align-items:flex-end;gap:2%;overflow:hidden}
.pl-dice-crowd img{height:100%;max-width:33%;object-fit:cover;object-position:50% 0;filter:drop-shadow(5px 5px 0 #121110);transition:transform .28s cubic-bezier(.2,1.5,.4,1);transform:translateY(16%)}
.pl-dice-crowd.lean img{transform:translateY(8%) scale(1.03)}
.pl-dice-crowd.up img{animation:pl-dice-hop .42s ease-out 2}
.pl-dice-crowd.down img{transform:translateY(24%) rotate(-3deg)}
.pl-dice-crowd img.pl-dice-sore{transform:translateY(0) scale(1.22);z-index:2;filter:drop-shadow(0 0 0 #c8201a) drop-shadow(8px 8px 0 #c8201a)}
@keyframes pl-dice-hop{40%{transform:translateY(-3%) scale(1.04)}}
.pl-dice-cv{position:absolute;inset:0;width:100%;height:100%}
.pl-dice-say{position:absolute;left:50%;top:40%;z-index:4;width:max-content;max-width:92%;padding:8px 18px 10px;transform:translate(-50%,-50%) rotate(-4deg);text-align:center;font:italic 900 40px/1 var(--display,Georgia,serif);background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:3px solid var(--ink,#121110);box-shadow:7px 7px 0 var(--ink,#121110);pointer-events:none;animation:pl-dice-slam .3s cubic-bezier(.2,1.5,.4,1) both}
.pl-dice-say b{display:block;margin-top:4px;font:700 17px/1.25 var(--body,Georgia,serif)}
.pl-dice-say.bad{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-dice-say.sum{top:auto;bottom:5%;left:auto;right:12px;transform:rotate(-5deg);font-size:52px;padding:4px 16px 8px;font-variant-numeric:lining-nums}
@keyframes pl-dice-slam{from{opacity:0;scale:2.2}}
.pl-dice-blade{display:block;width:150px;height:26px;margin:6px auto 0;animation:pl-dice-draw .3s cubic-bezier(.2,1.5,.4,1) .12s both}
@keyframes pl-dice-draw{from{transform:translateX(90px) scaleX(.1)}}
.pl-dice-bot{z-index:3;padding:12px 16px 14px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-top:4px solid var(--ink,#121110)}
.pl-dice-need{display:flex;align-items:center;gap:12px;min-height:56px}
.pl-dice-need strong{flex:none;min-width:64px;padding:0 10px 5px;text-align:center;font:italic 900 50px/1 var(--display,Georgia,serif);font-variant-numeric:lining-nums;background:var(--red,#c8201a);color:var(--paper,#f6f1e3);transform:rotate(-3deg)}
.pl-dice-need strong.new{animation:pl-dice-slam .28s ease-out both}
.pl-dice-need div{flex:1;min-width:0}
.pl-dice-need em{display:block;margin-top:3px;font:700 16px/1.2 var(--body,Georgia,serif)}
.pl-dice-bar{height:10px;margin-top:5px;border:2px solid var(--ink,#121110);background:#fff8e6}
.pl-dice-bar i{display:block;height:100%;transform-origin:0 0;transition:transform .3s;background:var(--ink,#121110)}
.pl-dice-bar.hot i{background:var(--red,#c8201a)}
.pl-dice-rule{margin:0 0 8px;font:600 16px/1.3 var(--body,Georgia,serif)}
.pl-dice-row{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-top:10px;min-height:56px}
.pl-dice-row button{min-height:56px;padding:6px 8px;font:800 16px/1.1 var(--label,sans-serif);letter-spacing:.02em;text-transform:none;border:2.5px solid var(--ink,#121110);background:var(--paper,#f6f1e3);color:var(--ink,#121110);box-shadow:4px 4px 0 var(--ink,#121110);cursor:pointer}
.pl-dice-row button:active{transform:translate(3px,3px);box-shadow:1px 1px 0 var(--ink,#121110)}
.pl-dice-row .go{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-dice-row .one{grid-column:1/3}
.pl-dice-row button small{display:block;margin-top:3px;font:700 14px/1.1 var(--label,sans-serif)}
.pl-dice-row button:disabled{opacity:.35}
.pl-dice-g.shake .pl-dice-st{animation:pl-dice-jolt .22s linear}
@keyframes pl-dice-jolt{25%{transform:translate(-5px,3px)}60%{transform:translate(5px,-2px)}}
.pl-dice-grow{animation:pl-dice-grow .35s cubic-bezier(.2,1.5,.4,1)}
@keyframes pl-dice-grow{35%{transform:scale(1.28) rotate(-3deg);color:#f0c24b}}
.pl-dice-fuse{height:8px;margin-top:10px;background:var(--red,#c8201a);transform-origin:0 0}
@media (min-width:760px){.pl-dice-g{left:50%;right:auto;width:560px;margin-left:-280px;box-shadow:0 0 0 4px var(--ink,#121110)}}
@media (max-height:680px){.pl-dice-pot{font-size:36px}.pl-dice-top{padding:6px 12px 8px}.pl-dice-bot{padding:8px 12px 10px}.pl-dice-rule{font-size:15px;margin-bottom:4px}}
@media (max-height:500px) and (orientation:landscape){.pl-dice-g{left:0;width:100%;margin:0;grid-template:auto 1fr/1fr 330px}.pl-dice-st{grid-row:1/3}.pl-dice-top{grid-column:2;grid-row:1}.pl-dice-bot{grid-column:2;grid-row:2;border:0}}
.pl-dice-still *{animation:none!important;transition:none!important}
`;

// ── A little 3D: rotations as 9 numbers, dice as cubes drawn in ink ──

const I = [1, 0, 0, 0, 1, 0, 0, 0, 1];
const mul = (a, b) => {
  const o = [];
  for (let r = 0; r < 3; r++) for (let c = 0; c < 3; c++) o.push(a[r * 3] * b[c] + a[r * 3 + 1] * b[c + 3] + a[r * 3 + 2] * b[c + 6]);
  return o;
};
const turn = (x, y, z, a) => {
  const c = Math.cos(a), s = Math.sin(a), t = 1 - c;
  return [t * x * x + c, t * x * y - s * z, t * x * z + s * y, t * x * y + s * z, t * y * y + c, t * y * z - s * x, t * x * z - s * y, t * y * z + s * x, t * z * z + c];
};
const at = (m, v) => [m[0] * v[0] + m[1] * v[1] + m[2] * v[2], m[3] * v[0] + m[4] * v[1] + m[5] * v[2], m[6] * v[0] + m[7] * v[1] + m[8] * v[2]];
// Face value, its normal, and two axes across it.
const FACES = [
  [1, [0, 0, 1], [1, 0, 0], [0, 1, 0]], [6, [0, 0, -1], [1, 0, 0], [0, 1, 0]],
  [2, [0, -1, 0], [1, 0, 0], [0, 0, 1]], [5, [0, 1, 0], [1, 0, 0], [0, 0, 1]],
  [3, [1, 0, 0], [0, 1, 0], [0, 0, 1]], [4, [-1, 0, 0], [0, 1, 0], [0, 0, 1]],
];
const PIPS = { 1: [[0, 0]], 2: [[-1, -1], [1, 1]], 3: [[-1, -1], [0, 0], [1, 1]], 4: [[-1, -1], [1, -1], [-1, 1], [1, 1]], 5: [[-1, -1], [1, -1], [0, 0], [-1, 1], [1, 1]], 6: [[-1, -1], [1, -1], [-1, 0], [1, 0], [-1, 1], [1, 1]] };
/** The rotation that puts `n` on top, turned by `yaw`. */
function showing(n, yaw) {
  const up = { 1: I, 6: turn(1, 0, 0, Math.PI), 2: turn(1, 0, 0, -Math.PI / 2), 5: turn(1, 0, 0, Math.PI / 2), 3: turn(0, 1, 0, -Math.PI / 2), 4: turn(0, 1, 0, Math.PI / 2) }[n];
  return mul(turn(0, 0, 1, yaw), up);
}

/** Two dice thrown at the wall: their whole path, worked out back from the faces they must show. */
function path(r, values, push) {
  const dt = 1 / 120, R = 0.5;
  const d = values.map((_, i) => ({
    x: push.x * 0.4 + (i ? 0.55 : -0.55), y: 0.4 + i * 0.25, z: 1.2,
    vx: push.x * 2.4 + (r() - 0.5) * 1.6 + (i ? 0.5 : -0.5), vy: (8.6 + r() * 1.2) * push.f, vz: 3.4 + r() * 1.2, log: [], hits: [],
  }));
  const home = [[-1 - r() * 0.4, 1.7 + r() * 0.7], [0.55 + r() * 0.5, 1.3 + r() * 0.8]];
  let n = 0;
  for (; n < 260; n++) {
    let still = true;
    d.forEach((o, i) => {
      o.vz -= 24 * dt;
      o.x += o.vx * dt; o.y += o.vy * dt; o.z += o.vz * dt;
      let ground = false;
      if (o.z < R) {
        o.z = R; ground = true;
        if (o.vz < -1.2) { o.hits.push([n, Math.min(1, -o.vz / 8)]); o.vz *= -0.42; o.vx *= 0.8; o.vy *= 0.8; } else o.vz = 0;
      }
      if (o.y > 5.2 && o.vy > 0) { o.y = 5.2; o.vy *= -0.5; o.vx += (r() - 0.5) * 2; o.vz += 1.6; o.hits.push([n, 1]); }
      if (Math.abs(o.x) > 2.1 && o.x * o.vx > 0) { o.vx *= -0.6; }
      if (ground) {
        const k = Math.exp(-2.6 * dt);
        o.vx *= k; o.vy *= k;
        // A gentle slope to its own spot, so two dice never stop on top of each other.
        o.vx += (home[i][0] - o.x) * 5 * dt; o.vy += (home[i][1] - o.y) * 7 * dt;
      }
      if (n > 150) { o.vx *= 0.955; o.vy *= 0.955; }
      if (Math.hypot(o.vx, o.vy) > 0.06 || o.z > R + 0.01) still = false;
      o.log.push([o.x, o.y, o.z]);
    });
    const [a, b] = d, dx = b.x - a.x, dy = b.y - a.y, gap = Math.hypot(dx, dy) || 1;
    if (gap < 1.15 && Math.abs(a.z - b.z) < 1) {
      const p = (1.15 - gap) / 2 / gap, q = 1.2;
      a.x -= dx * p; a.y -= dy * p; b.x += dx * p; b.y += dy * p;
      a.vx -= dx * q * 0.2; a.vy -= dy * q * 0.2; b.vx += dx * q * 0.2; b.vy += dy * q * 0.2;
    }
    if (still && n > 60) break;
  }
  d.forEach((o, i) => {
    // Walk backwards from the final face, unrolling the ground each die covered.
    const L = o.log, last = L.length - 1;
    let k = last;
    while (k > 1 && Math.hypot(L[last][0] - L[k][0], L[last][1] - L[k][1]) < 0.3) k--;
    const dir = Math.atan2(L[last][1] - L[k][1], L[last][0] - L[k][0]);
    let m = showing(values[i], dir + Math.floor(r() * 4) * (Math.PI / 2));
    o.rot = new Array(L.length);
    let left = 0, done = 0;
    for (let j = last; j >= 0; j--) {
      o.rot[j] = m;
      if (!j) break;
      const vx = L[j][0] - L[j - 1][0], vy = L[j][1] - L[j - 1][1], step = Math.hypot(vx, vy);
      if (step < 1e-6) continue;
      left += step * 1.5 + (L[j][2] > R + 0.05 ? 0.035 : 0);
      // Near the end a die falls from face to face instead of gliding.
      const q = left / (Math.PI / 2), whole = Math.floor(q), f = q - whole;
      const want = q < 3 ? (whole + (f < 0.5 ? 4 * f * f * f : 1 - Math.pow(2 - 2 * f, 3) / 2)) * (Math.PI / 2) : left;
      m = mul(turn(-vy / step, vx / step, 0, -(want - done)), m);
      done = want;
    }
  });
  return { d, frames: n };
}

function paint(g, w, h, dice) {
  g.clearRect(0, 0, w, h);
  const u = Math.min(w / 6.2, h / 5.2);
  // The floor runs from the bottom edge (y 0) to the wall (y 5.2), seen from above the player.
  const P = (x, y, z) => { const s = 1 / (1 + y * 0.055); return [w / 2 + x * u * s * 1.18, h * 0.93 - y * h * 0.098 - z * u * 0.86 * s]; };
  const size = (y) => (u * 1.18) / (1 + y * 0.055);
  for (const o of dice) {
    const [sx, sy] = P(o.p[0] + (o.p[2] - 0.5) * 0.35, o.p[1] - 0.1, 0), s = size(o.p[1]) * (0.72 + (o.p[2] - 0.5) * 0.12);
    g.fillStyle = `rgba(18,17,16,${Math.max(0.12, 0.5 - o.p[2] * 0.1)})`;
    g.beginPath(); g.ellipse(sx + s * 0.16, sy + s * 0.05, s, s * 0.5, 0, 0, 7); g.fill();
  }
  // Seen from the player's side, tilted down.
  const cam = 0.94, cc = Math.cos(cam), cs = Math.sin(cam);
  [...dice].sort((a, b) => b.p[1] - a.p[1]).forEach((o) => {
    const s = size(o.p[1]) * 0.5 * (o.big || 1);
    // Lift the die so that its lowest corner, not its middle, touches the ground.
    const low = (Math.abs(o.m[6]) + Math.abs(o.m[7]) + Math.abs(o.m[8]) - 1) * 0.5;
    const [cx, cy] = P(o.p[0], o.p[1], o.p[2] + low);
    const to = (v) => { const [x, y, z] = at(o.m, v); return [cx + x * s, cy - (y * cc + z * cs) * s, -y * cs + z * cc]; };
    for (const [n, nn, a, b] of FACES) {
      if (to(nn)[2] <= 0.02) continue;
      const wn = at(o.m, nn);
      const q = (p, r) => to([nn[0] + a[0] * p + b[0] * r, nn[1] + a[1] * p + b[1] * r, nn[2] + a[2] * p + b[2] * r]);
      const light = wn[2] * 0.75 - wn[0] * 0.28 - wn[1] * 0.12;
      g.beginPath();
      [[-1, -1], [1, -1], [1, 1], [-1, 1]].forEach(([p, r], i) => { const [x, y] = q(p, r); i ? g.lineTo(x, y) : g.moveTo(x, y); });
      g.closePath();
      g.fillStyle = light > 0.45 ? '#f6f1e3' : light > 0.1 ? '#d9cba9' : '#b39f78';
      g.fill();
      g.lineWidth = Math.max(2.5, s * 0.13); g.lineJoin = 'round'; g.strokeStyle = '#121110'; g.stroke();
      g.fillStyle = n === 1 ? '#c8201a' : '#121110';
      const k = n === 1 ? 0.27 : 0.18;
      for (const [px, py] of PIPS[n]) {
        g.beginPath();
        for (let i = 0; i < 12; i++) { const [x, y] = q(px * 0.52 + Math.cos(i * 0.5236) * k, py * 0.52 + Math.sin(i * 0.5236) * k); i ? g.lineTo(x, y) : g.moveTo(x, y); }
        g.fill();
      }
    }
  });
}

const BLADE = '<svg class="pl-dice-blade" viewBox="0 0 150 26"><path d="M52 5h78l17 9q-9 7-24 7H52z" fill="#e9e0c8" stroke="#121110" stroke-width="3"/><path d="M3 6h50v15H8z" fill="#121110"/></svg>';

// ── The game ──

let live = null;

export function stop() {
  live?.halt();
}

export function play(host, opts = {}) {
  stop();
  return new Promise((resolve) => {
    const { lang = 'en', still = false, level = 'medium', seed = 1, first = false, stake = 60, hustler = false, muscle = false, cue, sfx = {}, juice, speed = 1 } = opts;
    const t = T[lang] || T.en, say = (k, v = {}) => t[k].replace(/\{(\w+)\}/g, (_, x) => v[x]);
    const cash = (n) => (lang === 'fr' ? `${Math.round(n).toLocaleString('fr-FR')} $` : `$${Math.round(n).toLocaleString('en-US')}`);
    const pays = opts.pays || PAYS.map((x) => x * stake), plan = deal(seed, { level, hustler }), r = rng(seed ^ 0x5bd1e995);
    const faces = opts.faces || ['g-2', 'g-5', 'g-7'];
    if (!document.getElementById('pl-dice-css')) document.head.append(Object.assign(document.createElement('style'), { id: 'pl-dice-css', textContent: CSS }));
    const el = (tag, cls, html = '') => Object.assign(document.createElement(tag), { className: cls, innerHTML: html });
    const g = el('div', `pl-dice-g${still ? ' pl-dice-still' : ''}`, `
      <header class="pl-dice-top"><small>${t.pot}</small><div class="pl-dice-pot">${cash(0)}</div>
        <div class="pl-dice-steps">${[1, 2, 3, 4, 5].map((n) => `<i>${cash(pays[n])}</i>`).join('')}</div></header>
      <div class="pl-dice-st"><div class="pl-dice-wall"></div><div class="pl-dice-crowd">${faces.map((f) => `<img src="/cast/${f}.webp" alt="">`).join('')}</div><div class="pl-dice-floor"></div><canvas class="pl-dice-cv" aria-hidden="true"></canvas></div>
      <footer class="pl-dice-bot"><p class="pl-dice-rule">${first ? t.first : ''}</p><div class="pl-dice-need"></div><div class="pl-dice-row"></div></footer>
      <p role="status" style="position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)"></p>`);
    host.append(g);
    const $ = (s) => g.querySelector(s);
    const cv = $('.pl-dice-cv'), stg = $('.pl-dice-st'), crowd = $('.pl-dice-crowd'), row = $('.pl-dice-row'), need = $('.pl-dice-need'), pot = $('.pl-dice-pot');
    const ctx = cv.getContext('2d');
    let W = 0, H = 0, dead = false, state = 'hand', round = 0, shown = 0, clock = 0, prev = 0, raf = 0;
    let sealed = null, waits = [], shake = 0, hold = null, dice = [];
    const hand = () => [0, 1].map((i) => ({ p: [i ? 0.88 : -0.88, 0.55, 0.5], m: showing([5, 3][i], i ? -0.35 : 0.3) }));

    const fit = () => {
      const k = Math.min(2, window.devicePixelRatio || 1);
      W = stg.clientWidth; H = stg.clientHeight;
      cv.width = W * k; cv.height = H * k;
      ctx.setTransform(k, 0, 0, k, 0, 0);
      draw();
    };
    const draw = () => paint(ctx, W, H, dice);
    // One clock for everything: it stands still while the tab is hidden.
    const frame = (now) => {
      raf = requestAnimationFrame(frame);
      const dt = document.hidden ? 0 : Math.min(50, now - (prev || now)) * speed;
      prev = now; clock += dt;
      step?.(dt / 1000);
      const ready = waits.filter((w) => w.at <= clock);
      waits = waits.filter((w) => w.at > clock);
      ready.forEach((w) => w.go());
    };
    let step = null;
    const wait = (ms) => new Promise((go) => waits.push({ at: clock + ms, go }));
    const sound = (n, o) => { try { cue?.(n, o); } catch { /* sound is a bonus */ } };
    // The richer sounds, when the page has them: they return a way to cut them short.
    const fx = (n, ...a) => { try { return sfx[n]?.(...a); } catch { return null; } };
    let hush = null;
    const shower = (size, o = {}) => { if (!still) { try { juice?.({ size, host: g, print: (n) => `+${cash(n)}`, ...o }); } catch { /* so is this */ } } };
    const note = (x) => ($('[role=status]').textContent = x);
    const big = (text, sub = '', cls = '') => { const b = el('div', `pl-dice-say ${cls}`, `${text}${sub ? `<b>${sub}</b>` : ''}`); stg.append(b); return b; };
    const clear = () => stg.querySelectorAll('.pl-dice-say').forEach((x) => x.remove());

    const end = (result) => {
      if (dead) return;
      dead = true;
      hush?.(); sound('shake', { on: false });
      cancelAnimationFrame(raf); size.disconnect();
      window.removeEventListener('keydown', key, true);
      g.remove();
      live = null;
      resolve(result);
    };
    // Closing midway cannot undo a throw: what the dice already decided stands.
    live = { halt: () => end(sealed) };

    let tally = 0;
    // The pot counts up to what it is now worth, `ms` long; losing it takes no time.
    const showPot = (n, ms = 0) => {
      const from = shown, me = ++tally, t0 = clock;
      shown = n;
      if (ms && !still) {
        const tick = () => { if (me !== tally || dead) return; const p = Math.min(1, (clock - t0) / ms); pot.textContent = cash(from + (n - from) * p); if (p < 1) wait(30).then(tick); };
        tick();
      } else pot.textContent = cash(n); pot.classList.remove('pl-dice-grow'); void pot.offsetWidth; pot.classList.add('pl-dice-grow');
    };
    const steps = (won, next = -1) => g.querySelectorAll('.pl-dice-steps i').forEach((x, i) => { x.className = i < won ? 'on' : i === next ? 'next' : ''; });
    const showNeed = () => {
      const n = plan.rounds[round].need, p = Math.round(odds(n) * 100);
      need.innerHTML = `<strong class="new">${n}+</strong><div><small>${t.need} ${n} ${t.plus}</small><em>${say('odds', { p })}</em><div class="pl-dice-bar${p < 60 ? ' hot' : ''}"><i style="transform:scaleX(${p / 100})"></i></div></div>`;
      steps(round, round);
    };
    const buttons = (list) => {
      row.replaceChildren(...list.map(([cls, html, go]) => { const b = el('button', cls, html); b.type = 'button'; b.addEventListener('click', go); return b; }));
    };
    const ask = () => {
      state = 'hand';
      clear(); dice = hand(); draw(); showNeed();
      crowd.className = 'pl-dice-crowd';
      if (round) $('.pl-dice-rule').style.visibility = 'hidden';
      if (!round) buttons([['go one', `${t.toss}<small>${t.hold}</small>`, () => toss()]]);
      else buttons([['', say('keep', { n: cash(pays[round]) }), keep], ['go', `${t.again}<small>${t.next} : ${cash(pays[round + 1])}</small>`.replace(' :', lang === 'fr' ? ' :' : ':'), () => toss()]]);
    };

    async function toss(push = { x: 0, f: 1 }) {
      if (state !== 'hand' || dead) return;
      state = 'air'; hold = null; shake = 0;
      sound('shake', { on: false }); sound('throw');
      row.querySelectorAll('button').forEach((b) => (b.disabled = true));
      clear();
      crowd.className = 'pl-dice-crowd lean';
      const { need: n, dice: vals } = plan.rounds[round], sum = vals[0] + vals[1];
      sealed = sum >= n ? { rounds: round + 1, bust: false, knife: false } : { rounds: round, bust: true, knife: false };
      const way = path(r, vals, push);
      const pose = (i) => { dice = way.d.map((o) => { const j = Math.min(i, o.log.length - 1); return { p: o.log[j], m: o.rot[j] }; }); draw(); };
      if (still) { pose(1e9); await wait(350); } else {
        let s = 0;
        const hits = way.d.flatMap((o) => o.hits).sort((a, b) => a[0] - b[0]);
        await new Promise((go) => {
          step = (dt) => {
            // The last tumbles run slower: that is where the money is.
            const left = way.frames - s, slow = odds(n) < 0.6 ? 0.6 : 0.95;
            s += dt * 120 * (left > 30 ? 1.5 : slow);
            // The wait sounds the same whatever is coming.
            if (!hush && left < 110) hush = fx('suspense', ((left - 30) / 180 + 30 / (120 * slow)) * 1000 / speed + 160) || (() => {});
            while (hits.length && hits[0][0] <= s) { const [, v] = hits.shift(); if (v > 0.5) { g.classList.remove('shake'); void g.offsetWidth; g.classList.add('shake'); } sound('dice', { v }); }
            pose(Math.floor(s));
            if (s >= way.frames) { step = null; go(); }
          };
        });
        await wait(140);
      }
      if (dead) return;
      hush?.(); hush = null;
      note(say('now', { n: sum }));
      const ok = sum >= n;
      big(sum, ok && round ? say('run', { n: round + 1 }) : '', ok ? 'sum' : 'sum bad');
      sound(ok ? 'stamp' : 'miss');
      await wait(ok ? 260 : 420);
      if (dead) return;
      if (!ok) return bust();
      round++;
      crowd.className = 'pl-dice-crowd up';
      // Each throw won in a row pays with a bigger, higher sound: the ladder is the pot's own.
      const size = round === 5 ? 'huge' : round > 2 ? 'good' : 'small', ms = { small: 380, good: 640, huge: 1150 }[size];
      steps(round); g.querySelectorAll('.pl-dice-steps i')[round - 1].classList.add('hot');
      shower(size, { from: { x: stg.getBoundingClientRect().left + W / 2, y: stg.getBoundingClientRect().top + H * 0.55 }, to: pot });
      fx('win', size, { step: round - 1 });
      showPot(pays[round], ms);
      if (round < 3) hush = fx('count', ms, { step: round - 1, bell: false, wait: 120 });
      if (round === 5) { await wait(1500); return keep(); }
      await wait(still ? 250 : 560);
      hush = null;
      if (dead) return;
      ask();
    }

    async function bust() {
      state = 'end';
      crowd.className = 'pl-dice-crowd down';
      big(t.bust, say('busted', { n: plan.rounds[round].need }), 'bad'); showPot(0); steps(0); note(`${t.bust}. ${say('busted', { n: plan.rounds[round].need })}`); sound('bad');
      buttons([]);
      await wait(1000);
      end({ rounds: round, bust: true, knife: false });
    }

    async function keep() {
      if (dead || !round || state === 'end' || (state === 'air' && round < 5)) return;
      state = 'end'; clear();
      let knife = false;
      if (plan.sore && round > 1) {
        knife = await sore();
        if (dead) return;
      }
      clear();
      const sub = knife ? (muscle ? t.muscle : t.cut) : say('kept', { n: cash(shown) });
      big(round === 5 && !knife ? t.sweep : knife && !muscle ? t.knife : cash(shown), sub, knife && !muscle ? 'bad' : '');
      note(sub); buttons([]);
      if (knife && !muscle) sound('bad');
      else if (round < 5) { const size = round > 2 ? 'good' : 'small'; fx('win', size, { step: round }); shower(size, { from: stg, amount: shown }); }
      await wait(round < 5 ? 1250 : 700);
      end({ rounds: round, bust: false, knife });
    }

    /** A sore loser goes for the pot. Muscle handles it; alone, be quick. True if the knife came out. */
    async function sore() {
      const who = crowd.children[Math.min(1, crowd.children.length - 1)];
      crowd.className = 'pl-dice-crowd'; who?.classList.add('pl-dice-sore');
      big(t.knife + BLADE, '', 'bad'); note(t.knife); sound('threat');
      need.innerHTML = '';
      sealed = { rounds: round, bust: false, knife: true };
      if (muscle) { buttons([]); await wait(800); return true; }
      const span = still ? 4000 : { easy: 1900, medium: 1500, hard: 1150 }[level] || 1500;
      return new Promise((go) => {
        const fuse = el('div', 'pl-dice-fuse');
        need.append(fuse);
        // A thumb already on its way down should not win this by accident.
        const from = clock + 220;
        let over = false;
        const done = (cut) => { if (over) return; over = true; step = null; if (!cut) { clear(); big(t.safe); } wait(cut ? 0 : 520).then(() => go(cut)); };
        buttons([['go one', t.grab, () => clock >= from && done(false)]]);
        row.firstChild.focus({ preventScroll: true });
        step = () => { const k = 1 - (clock - from) / span; fuse.style.transform = `scaleX(${Math.max(0, Math.min(1, k))})`; if (k <= 0) done(true); };
      });
    }

    const leave = () => {
      if (dead || state === 'end' || state === 'air') return;
      if (round) keep(); else end(null);
    };

    // ── Hand: hold to shake, flick to throw. A plain tap throws too. ──
    stg.addEventListener('pointerdown', (e) => {
      if (state !== 'hand' || hold) return;
      e.preventDefault();
      try { stg.setPointerCapture(e.pointerId); } catch { /* a made-up pointer */ }
      sound('shake', { on: true });
      hold = { id: e.pointerId, x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, at: clock, trail: [[e.clientX, e.clientY, performance.now()]] };
      crowd.classList.add('lean');
      if (still) return;
      step = (dt) => {
        if (!hold) return;
        shake = Math.min(1, shake + dt * 5);
        const s = clock / 1000, rect = stg.getBoundingClientRect(), hx = ((hold.x - rect.left) / W - 0.5) * 4, hy = Math.max(0.2, Math.min(2.2, (1 - (hold.y - rect.top) / H) * 4));
        dice = [0, 1].map((i) => {
          const a = s * 31 + i * 2.2;
          return { p: [hx * shake + (i ? 0.72 : -0.72) + Math.sin(a) * 0.09 * shake, 0.55 + (hy - 0.55) * shake + (i ? 0.2 : 0), 0.9 + Math.abs(Math.sin(a * 0.7)) * 0.5 * shake], m: mul(turn(0.6, 0.8, 0, s * 9 + i), showing(5 - i * 2, i)) };
        });
        draw();
      };
    });
    stg.addEventListener('pointermove', (e) => {
      if (!hold || e.pointerId !== hold.id) return;
      hold.x = e.clientX; hold.y = e.clientY;
      hold.trail.push([e.clientX, e.clientY, performance.now()]);
      if (hold.trail.length > 8) hold.trail.shift();
    });
    const release = (e) => {
      if (!hold || e.pointerId !== hold.id) return;
      const [a, b] = [hold.trail[0], hold.trail[hold.trail.length - 1]], ms = Math.max(16, b[2] - a[2]);
      const vx = (b[0] - a[0]) / ms, vy = (a[1] - b[1]) / ms;
      step = null; hold = null;
      if (e.type === 'pointercancel') { sound('shake', { on: false }); dice = hand(); draw(); return; }
      toss({ x: Math.max(-1, Math.min(1, vx * 0.9)), f: Math.max(0.86, Math.min(1.16, 0.9 + vy * 0.14)) });
    };
    stg.addEventListener('pointerup', release);
    stg.addEventListener('pointercancel', release);
    const key = (e) => {
      if (dead) return;
      if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); leave(); return; }
      if (!['1', '2', ' ', 'Enter'].includes(e.key)) return;
      if ((e.key === ' ' || e.key === 'Enter') && g.contains(document.activeElement) && document.activeElement.tagName === 'BUTTON' && !e.repeat) return;
      e.preventDefault(); e.stopPropagation();
      if (e.repeat) return;
      const b = row.querySelectorAll('button:not(:disabled)');
      (e.key === '1' ? b[0] : b[b.length - 1])?.click();
    };
    window.addEventListener('keydown', key, true);
    const size = new ResizeObserver(() => dead || fit());
    size.observe(stg);
    raf = requestAnimationFrame(frame);
    fit(); ask();
  });
}
