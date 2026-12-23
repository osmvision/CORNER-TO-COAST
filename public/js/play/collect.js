// Collect: run the street, take the envelopes, be back in the car before the patrol turns the corner.
// The more you carry, the slower you run. Contract: play(host, opts) -> { bags: 0..10, caught } | null.

const L = 176; // the street's length, in units; the car waits at CAR, the patrol comes from L
const CAR = { u: 9, v: 0 };
const BEAM = 26; // how far ahead the patrol sees
const SPEED = 66;

const mulberry = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));

// ── The rules, without any drawing: also played by the test's simulated players ──

export function create({ corners = 3, heat = 0, level = 'medium', seed = 1 } = {}) {
  const r = mulberry(seed | 0);
  const n = clamp(5 + corners, 6, 10);
  const ease = { easy: 1.16, medium: 1, hard: 0.88 }[level] ?? 1;
  const T = (9 + (n - 6) * 0.36 - clamp(heat, 0, 100) * 0.014) * ease * (0.93 + r() * 0.14);
  const doors = [];
  for (let i = 0; i < n; i++) {
    const u = 38 + ((i + 0.5 + (r() - 0.5) * 0.5) / n) * 128;
    doors.push({ u, v: i % 2 ? 37 : -37, value: 1, open: 0, state: 0 });
  }
  if (r() < 0.5) doors.forEach((d) => (d.v = -d.v));
  // A few doors open at once; the others light up while you're out there, the fat ones last.
  const order = doors.map((_, i) => i).sort(() => r() - 0.5);
  order.forEach((k, i) => (doors[k].open = i < 3 ? 0 : 1.2 + ((i - 3) / Math.max(1, n - 4)) * T * 0.5 + r() * 0.6));
  for (let extra = 10 - n, i = n - 1; extra > 0 && i >= 0; extra--, i--) doors[order[i]].value = 2;
  doors.forEach((d) => (d.state = d.open ? 0 : 1));
  // The patrol: stops at lights, speeds up, always shown on the meter.
  const legs = Array.from({ length: 7 }, (_, i) => ({ d: 0.7 + r() * 0.6, k: i && r() < 0.24 ? 0.12 : r() < 0.3 ? 1.6 : 1 }));
  const area = legs.reduce((a, l) => a + l.d * l.k, 0), len = legs.reduce((a, l) => a + l.d, 0);
  legs.forEach((l) => { l.d *= T / len; l.k *= len / area; });
  return { t: 0, T, doors, legs, leg: 0, left: legs[0].d, near: 0, cop: null, u: CAR.u, v: CAR.v, face: 1, moving: false,
    target: null, home: false, bags: 0, over: false, caught: false, got: null };
}

export function step(s, dt) {
  if (s.over) return;
  s.t += dt;
  s.got = null;
  for (let rest = dt; rest > 0 && s.leg < s.legs.length;) {
    const d = Math.min(rest, s.left);
    s.near += (d * s.legs[s.leg].k) / s.T;
    rest -= d;
    if ((s.left -= d) <= 1e-6) s.left = s.legs[++s.leg]?.d ?? 0;
  }
  if (s.near >= 0.999 && s.cop === null) s.cop = L + BEAM;
  if (s.cop !== null) s.cop -= 78 * dt;
  for (const d of s.doors) if (!d.state && s.t >= d.open) d.state = 1;
  lightUp(s, s.t + 0.3);
  const goal = s.home ? CAR : s.target;
  s.moving = false;
  if (goal) {
    const du = goal.u - s.u, dv = goal.v - s.v, far = Math.hypot(du, dv);
    const go = SPEED * (1 - 0.034 * s.bags) * dt;
    if (dv) s.face = Math.sign(dv);
    if (far <= go) { s.u = goal.u; s.v = goal.v; if (!s.home) s.target = null; }
    else { s.u += (du / far) * go; s.v += (dv / far) * go; s.moving = true; }
  }
  for (const d of s.doors) {
    if (d.state === 1 && Math.hypot(d.u - s.u, d.v - s.v) < 9) {
      d.state = 2;
      s.bags = Math.min(10, s.bags + d.value);
      s.got = d;
    }
  }
  if (s.home && Math.hypot(CAR.u - s.u, CAR.v - s.v) < 4) s.over = true;
  else if (s.cop !== null && s.cop - BEAM <= s.u) s.over = s.caught = true;
}

/** Never an empty street: when no door is lit, the next one opens by `at`. */
function lightUp(s, at) {
  if (s.doors.some((d) => d.state === 1)) return;
  const next = s.doors.filter((d) => !d.state).sort((a, b) => a.open - b.open)[0];
  if (next) next.open = Math.min(next.open, at);
}

/** Seconds from (u, v) back to the car, with what you carry now. */
export const wayHome = (s, u = s.u, v = s.v, bags = s.bags) => Math.hypot(u - CAR.u, v - CAR.v) / (SPEED * (1 - 0.034 * bags));

// ── The screen ──

const T9N = {
  en: { kicker: 'The collection', how: 'Drag to run. Grab the envelopes. The more you carry, the slower you run.',
    howStill: 'Tap a lit door. Time only passes when you move.', patrol: 'Patrol', here: 'Here', close: 'Close',
    out: (n) => (n ? `Get out with ${n}` : 'Get out'), clean: 'Away clean', bust: 'Busted', none: 'Empty hands',
    bags: (n) => (n === 1 ? '1 envelope' : `${n} envelopes`), drop: 'Half of it stays on the pavement', start: 'Touch the street to start' },
  fr: { kicker: 'La tournée', how: 'Glisse pour courir. Prends les enveloppes. Plus tu portes, moins tu cours vite.',
    howStill: 'Touche une porte allumée. Le temps ne passe que si tu bouges.', patrol: 'Patrouille', here: 'Ici', close: 'Fermer',
    out: (n) => (n ? `Filer avec ${n}` : 'Filer'), clean: 'Ni vu ni connu', bust: 'La police !', none: 'Les mains vides',
    bags: (n) => (n === 1 ? '1 enveloppe' : `${n} enveloppes`), drop: 'La moitié reste sur le trottoir', start: 'Touche la rue pour commencer' },
};

const CSS = `
.pl-collect{position:absolute;inset:0;overflow:hidden;background:#1d1b18;color:var(--paper,#f6f1e3);font-family:var(--body,Georgia,serif);
 touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none}
.pl-collect canvas{position:absolute;inset:0;width:100%;height:100%;display:block}
.pl-collect-top{position:absolute;left:0;right:0;top:0;padding:calc(10px + env(safe-area-inset-top,0px)) 14px 10px;pointer-events:none;
 background:var(--ink,#121110);border-bottom:3px solid var(--paper,#f6f1e3)}
.pl-collect-top b{display:block;min-height:46px;font:900 1.375rem/1.1 var(--display,Georgia,serif);font-style:italic}
.pl-collect-top p{margin:0;font-size:.9375rem;line-height:1.3}
.pl-collect-x{position:absolute;right:6px;top:calc(6px + env(safe-area-inset-top,0px));width:48px;height:48px;border:0;background:none;
 color:var(--paper,#f6f1e3);font:400 1.75rem/1 var(--label,sans-serif);cursor:pointer}
.pl-collect-m{display:flex;align-items:center;gap:8px;margin-top:8px;font:800 .875rem/1 var(--label,sans-serif)}
.pl-collect-m i{position:relative;flex:1;height:14px;border:2px solid var(--paper,#f6f1e3);overflow:hidden}
.pl-collect-m i::before{content:"";position:absolute;inset:0;background:var(--red,#c8201a);transform-origin:0 0;transform:scaleX(var(--n,0))}
.pl-collect-m.hot{animation:pl-collect-hot .34s steps(2) infinite}
.pl-collect.still .pl-collect-m.hot{animation:none;color:#ff9d8f}
@keyframes pl-collect-hot{50%{color:#ff9d8f}}
.pl-collect-go{position:absolute;left:50%;bottom:calc(12px + env(safe-area-inset-bottom,0px));transform:translateX(-50%);width:min(340px,calc(100% - 28px));
 min-height:56px;border:3px solid var(--ink,#121110);outline:3px solid var(--paper,#f6f1e3);background:var(--red,#c8201a);color:var(--paper,#f6f1e3);
 font:900 1.0625rem/1.1 var(--label,sans-serif);cursor:pointer}
.pl-collect-go:disabled{background:var(--ink-2,#3d3a35)}
.pl-collect-end{position:absolute;left:50%;top:46%;transform:translate(-50%,-50%) rotate(-4deg);width:min(310px,80%);padding:16px 18px;text-align:center;
 background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:4px solid var(--ink,#121110);box-shadow:8px 8px 0 var(--ink,#121110)}
.pl-collect:not(.still) .pl-collect-end{animation:pl-collect-in .22s cubic-bezier(.2,1.3,.4,1) backwards}
.pl-collect-end.late{animation-delay:.3s!important}
@keyframes pl-collect-in{from{transform:translate(-50%,-50%) rotate(-9deg) scale(1.5);opacity:0}}
.pl-collect-end b{display:block;font:900 2.25rem/1.02 var(--display,Georgia,serif);font-style:italic}
.pl-collect-end.bad b{color:var(--red-text,#9e1711)}
.pl-collect-end span{display:block;margin-top:6px;font:800 1.0625rem/1.25 var(--label,sans-serif)}
/* The top right corner belongs to the frame's own buttons. */
@media (min-width:640px){.pl-collect-top b{min-height:0}.pl-collect-top p{margin:2px 150px 0 0}}
@media (max-height:480px){.pl-collect-m{margin:6px 150px 0 0}.pl-collect-go{min-height:48px;bottom:8px}}
`;

let live = null;
export function stop() { live?.finish(null); }

export function play(host, opts = {}) {
  stop();
  return new Promise((resolve) => {
    if (!document.getElementById('pl-collect-css')) {
      const st = document.createElement('style');
      st.id = 'pl-collect-css';
      st.textContent = CSS;
      document.head.append(st);
    }
    const L10 = T9N[opts.lang === 'fr' ? 'fr' : 'en'], still = !!opts.still, s = create(opts);
    const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
    const root = el('div', `pl-collect${still ? ' still' : ''}`), cv = el('canvas'), top = el('div', 'pl-collect-top');
    const how = el('p', '', still ? L10.howStill : L10.how), meter = el('div', 'pl-collect-m');
    const bar = el('i'), out = el('button', 'pl-collect-go', L10.start), x = el('button', 'pl-collect-x', '\u00d7');
    x.setAttribute('aria-label', L10.close);
    out.disabled = true;
    cv.setAttribute('role', 'img');
    cv.setAttribute('aria-label', still ? L10.howStill : L10.how);
    meter.append(el('span', '', L10.patrol), bar, el('span', '', L10.here));
    top.append(el('b', '', L10.kicker), how, meter);
    root.append(cv, top, x, out);
    host.append(root);
    const g = cv.getContext('2d');
    let W = 0, H = 0, wide = false, box, bg, k = 1, raf = 0, last = 0, begun = false, done = false, held = false, floats = [], flash = 0, clock = 0, shown = '', timer = 0;
    const keys = new Set();

    const P = (u, v) => wide ? [box.x + (u / L) * box.w, box.y + box.h / 2 + (v / 50) * (box.h / 2)] : [box.x + box.w / 2 + (v / 50) * (box.w / 2), box.y + box.h - (u / L) * box.h];
    const back = (x, y) => wide ? { u: ((x - box.x) / box.w) * L, v: ((y - box.y - box.h / 2) / (box.h / 2)) * 50 } : { u: ((box.y + box.h - y) / box.h) * L, v: ((x - box.x - box.w / 2) / (box.w / 2)) * 50 };

    function size() {
      const b = root.getBoundingClientRect(), dpr = Math.min(2, window.devicePixelRatio || 1);
      if (!b.width) return;
      W = b.width; H = b.height; wide = W > H * 1.1;
      const head = top.offsetHeight, foot = H < 480 ? 64 : 82;
      const bw = wide ? Math.min(W, 1180) : Math.min(W, 560);
      box = { x: (W - bw) / 2, y: head, w: bw, h: H - head - foot };
      if (wide && box.h > 520) { box.y += (box.h - 520) / 2; box.h = 520; }
      k = clamp(Math.min(wide ? box.h / 330 : box.w / 390, wide ? box.w / 700 : box.h / 520), 0.72, 1.35);
      cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr);
      bg = document.createElement('canvas');
      bg.width = cv.width; bg.height = cv.height;
      const c = bg.getContext('2d');
      c.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      street(c);
      draw();
    }

    // A rectangle given in street units.
    const rect = (c, u0, v0, u1, v1) => { const [ax, ay] = P(u0, v0), [bx, by] = P(u1, v1); c.beginPath(); c.rect(Math.min(ax, bx), Math.min(ay, by), Math.abs(bx - ax), Math.abs(by - ay)); };

    function street(c) {
      const r = mulberry((opts.seed | 0) + 99);
      c.fillStyle = '#1d1b18'; c.fillRect(0, 0, W, H);
      rect(c, 0, -50, L, 50); c.fillStyle = '#8c8270'; c.fill();
      rect(c, 0, -21, L, 21); c.fillStyle = '#35322d'; c.fill();
      // Newsprint dots on the pavement, tyre-dark asphalt between.
      c.fillStyle = 'rgba(18,17,16,.16)';
      for (let y = box.y; y < box.y + box.h; y += 7) for (let i = box.x + ((y / 7) & 1) * 3.5; i < box.x + box.w; i += 7) { c.fillRect(i, y, 1.7, 1.7); }
      c.fillStyle = '#cbbf9f';
      for (let u = 34; u < L - 7; u += 15) { rect(c, u, -0.8, u + 7, 0.8); c.fill(); }
      c.strokeStyle = '#121110'; c.lineWidth = 2.5;
      for (const v of [-21, 21]) { c.beginPath(); c.moveTo(...P(0, v)); c.lineTo(...P(L, v)); c.stroke(); }
      const inks = ['#6b3a2e', '#4d5a4a', '#7a6541', '#3f4d5c', '#5b4355'];
      for (const side of [-1, 1]) {
        for (let u = 0; u < L;) {
          const w = 20 + r() * 14, e = Math.min(L, u + w);
          rect(c, u, side * 50, e, side * 40); c.fillStyle = inks[(r() * inks.length) | 0]; c.fill(); c.lineWidth = 2.5; c.strokeStyle = '#121110'; c.stroke();
          rect(c, u + 2, side * 50, e - 2, side * 46); c.fillStyle = 'rgba(18,17,16,.35)'; c.fill();
          if (r() < 0.6) for (let i = u + 1, n = 0; i < e - 1; i += 2.6, n++) { rect(c, i, side * 40, Math.min(e - 1, i + 2.6), side * 37.4); c.fillStyle = n % 2 ? '#e9e0c8' : '#3d3a35'; c.fill(); }
          u = e;
        }
      }
      for (const d of s.doors) {
        const sd = Math.sign(d.v);
        rect(c, d.u - 5.5, sd * 47, d.u + 5.5, sd * 39.5); c.fillStyle = '#121110'; c.fill(); c.lineWidth = 2; c.strokeStyle = '#f6f1e3'; c.stroke();
      }
      // A crossing in front of the car, a manhole and the drains, so the street isn't empty.
      c.fillStyle = '#cbbf9f';
      for (let v = -18; v < 18; v += 7.2) { rect(c, 20.5, v, 28, v + 3.6); c.fill(); }
      for (const [u, v] of [[70, 9], [126, -10]]) { const [a, b] = P(u, v); c.fillStyle = '#26231f'; c.strokeStyle = '#121110'; c.lineWidth = 2; c.beginPath(); c.arc(a, b, 9 * k, 0, 7); c.fill(); c.stroke(); c.beginPath(); c.arc(a, b, 5 * k, 0, 7); c.stroke(); }
      c.fillStyle = '#121110';
      for (const [u, v] of [[52, 19], [100, -21], [148, 19]]) for (let i = 0; i < 4; i++) { rect(c, u + i * 1.6, v, u + i * 1.6 + 0.8, v + 2); c.fill(); }
    }

    function envelope(a, b, w, fat) {
      const h = w * 0.66;
      g.save(); g.translate(a, b); g.rotate(-0.08);
      g.fillStyle = '#121110'; g.fillRect(-w / 2 + 3, -h / 2 + 3, w, h);
      g.fillStyle = '#f6f1e3'; g.strokeStyle = '#121110'; g.lineWidth = 2;
      g.fillRect(-w / 2, -h / 2, w, h); g.strokeRect(-w / 2, -h / 2, w, h);
      g.beginPath(); g.moveTo(-w / 2, -h / 2); g.lineTo(0, h * 0.12); g.lineTo(w / 2, -h / 2); g.stroke();
      if (fat) { g.fillStyle = '#c8201a'; g.beginPath(); g.arc(w / 2 - 1, -h / 2, 10 * k, 0, 7); g.fill(); g.stroke(); g.fillStyle = '#f6f1e3'; g.font = `900 ${Math.max(13, 13 * k)}px "Libre Franklin",sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText('2', w / 2 - 1, -h / 2 + 1); }
      g.restore();
    }

    function car(u, v, police) {
      const [a, b] = P(u, v), n = 23 * k, m = 12.5 * k;
      g.save(); g.translate(a, b); g.rotate((wide ? 0 : -Math.PI / 2) + (police ? Math.PI : 0));
      const body = (o, fill) => { g.fillStyle = fill; g.beginPath(); g.moveTo(-n - o, -m - o); g.lineTo(n - 5 + o, -m - o); g.lineTo(n + o, -m + 5); g.lineTo(n + o, m - 5); g.lineTo(n - 5 + o, m + o); g.lineTo(-n - o, m + o); g.closePath(); g.fill(); };
      body(5, '#f6f1e3'); body(2.5, '#121110'); body(0, police ? '#e9e0c8' : '#9e1711');
      g.fillStyle = '#121110'; g.fillRect(-n * 0.5, -m * 0.78, n * 0.95, m * 1.56);
      g.fillStyle = police ? '#e9e0c8' : '#c8201a'; g.fillRect(-n * 0.32, -m * 0.72, n * 0.55, m * 1.44);
      if (police) { const on = still || (clock * 6) % 2 < 1; g.fillStyle = on ? '#c8201a' : '#2f6f8f'; g.fillRect(-3, -m * 0.8, 6, m * 0.8); g.fillStyle = on ? '#2f6f8f' : '#c8201a'; g.fillRect(-3, 0, 6, m * 0.8); }
      g.restore();
    }

    // The runner: a cut-out with a cream edge, two strides, and a sack that grows.
    function runner() {
      const [a, b] = P(s.u, s.v), q = 1.38 * k, st = s.moving && !still ? Math.sin(clock * 21) : 0.5;
      g.save(); g.translate(a, b - 4 * k - Math.abs(st) * 3 * k); g.scale(q * (s.face < 0 ? -1 : 1), q);
      const shape = () => {
        g.beginPath(); g.moveTo(-3, 6); g.lineTo(-3 - st * 8, 19); g.moveTo(3, 6); g.lineTo(3 + st * 8, 19); g.stroke();
      };
      const sack = 5 + s.bags * 0.85;
      const blob = (grow, fill) => {
        g.fillStyle = fill; g.strokeStyle = fill; g.lineCap = 'round'; g.lineJoin = 'round';
        g.lineWidth = 5 + grow * 2; shape();
        g.beginPath(); g.roundRect(-8 - grow, -9 - grow, 16 + grow * 2, 17 + grow * 2, 5); g.fill();
        g.beginPath(); g.arc(1, -16, 7.5 + grow, 0, 7); g.fill();
        if (s.bags) { g.beginPath(); g.arc(-11, 0, sack + grow, 0, 7); g.fill(); }
      };
      blob(4.5, '#f6f1e3'); blob(2, '#121110');
      g.strokeStyle = '#3d3a35'; g.lineWidth = 5; shape();
      g.fillStyle = '#c8201a'; g.beginPath(); g.roundRect(-8, -9, 16, 17, 5); g.fill();
      g.fillStyle = '#d9a877'; g.beginPath(); g.arc(1, -16, 7, 0, 7); g.fill();
      g.fillStyle = '#121110'; g.beginPath(); g.arc(1, -18, 7.5, Math.PI, 0); g.fill(); g.fillRect(1, -19, 12, 3);
      if (s.bags) { g.fillStyle = '#b8860b'; g.beginPath(); g.arc(-11, 0, sack, 0, 7); g.fill(); g.fillStyle = '#121110'; g.font = '900 9px "Libre Franklin",sans-serif'; g.textAlign = 'center'; g.textBaseline = 'middle'; g.save(); g.translate(-11, 0.5); if (s.face < 0) g.scale(-1, 1); g.fillText('$', 0, 0); g.restore(); }
      g.restore();
    }

    function draw() {
      if (!bg) return;
      g.save(); g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(bg, 0, 0); g.restore();
      for (const d of s.doors) {
        if (d.state !== 1) continue;
        const sd = Math.sign(d.v), pop = still || !d.open ? 1 : clamp((s.t - d.open) * 5, 0.2, 1);
        const [ax, ay] = P(d.u, sd * 40), [bx, by] = P(d.u, sd * 20);
        g.fillStyle = 'rgba(255,214,120,.42)';
        g.beginPath();
        if (wide) { g.moveTo(ax - 13 * k, ay); g.lineTo(ax + 13 * k, ay); g.lineTo(bx + 25 * k, by); g.lineTo(bx - 25 * k, by); }
        else { g.moveTo(ax, ay - 13 * k); g.lineTo(ax, ay + 13 * k); g.lineTo(bx, by + 25 * k); g.lineTo(bx, by - 25 * k); }
        g.fill();
        rect(g, d.u - 5.5, sd * 47, d.u + 5.5, sd * 39.5); g.fillStyle = '#ffd678'; g.fill();
        const [ex, ey] = P(d.u, d.v * 0.9);
        envelope(ex, ey - (still ? 0 : Math.abs(Math.sin(clock * 3 + d.u)) * 4), 37 * k * pop * (d.value > 1 ? 1.15 : 1), d.value > 1);
      }
      // The way you're going.
      const goal = s.home ? CAR : s.target;
      if (goal && begun) { const [a, b] = P(s.u, s.v), [c, d] = P(goal.u, goal.v); g.strokeStyle = 'rgba(246,241,227,.75)'; g.lineWidth = 3; g.setLineDash([3, 8]); g.beginPath(); g.moveTo(a, b); g.lineTo(c, d); g.stroke(); g.setLineDash([]); }
      if (!s.over || s.caught) { car(CAR.u, CAR.v, false); runner(); } else car(CAR.u - flash * 60, CAR.v, false);
      // The patrol: a glow on the walls first, then the headlights, then the car.
      const glow = clamp((s.near - 0.55) / 0.45, 0, 1);
      if (glow > 0) {
        const [a, b] = P(L, 0), rad = (wide ? box.w : box.h) * (0.16 + glow * 0.3), blink = still ? 0.8 : 0.55 + 0.45 * Math.sin(clock * (8 + glow * 8));
        const gr = g.createRadialGradient(a, b, 0, a, b, rad);
        gr.addColorStop(0, blink > 0.6 ? `rgba(200,32,26,${0.72 * glow})` : `rgba(47,111,143,${0.8 * glow})`); gr.addColorStop(1, 'rgba(0,0,0,0)');
        g.fillStyle = gr; g.fillRect(box.x, box.y, box.w, box.h);
      }
      if (s.cop !== null) {
        const c = Math.max(s.cop, 0), [a, b] = P(c, 0), [e, f] = P(c - BEAM, -46), [m, n] = P(c - BEAM, 46);
        g.fillStyle = 'rgba(255,240,190,.6)'; g.beginPath(); g.moveTo(a, b); g.lineTo(e, f); g.lineTo(m, n); g.closePath(); g.fill();
        car(c, 0, true);
      }
      for (const f of floats) { const [a, b] = P(f.u, f.v * 0.75); g.globalAlpha = clamp(f.life * 2.2, 0, 1); g.font = `900 ${24 * k}px "Playfair Display",Georgia,serif`; g.textAlign = 'center'; g.lineWidth = 6; g.strokeStyle = '#121110'; g.lineJoin = 'round'; const y = b - 40 * k - (still ? 0 : (0.8 - f.life) * 34); g.strokeText(`+${f.n}`, a, y); g.fillStyle = '#ffd678'; g.fillText(`+${f.n}`, a, y); g.globalAlpha = 1; }
    }

    function hud() {
      bar.style.setProperty('--n', clamp(s.near, 0, 1).toFixed(3));
      meter.classList.toggle('hot', s.near > 0.72);
      const label = begun ? L10.out(s.bags) : L10.start;
      if (label !== shown) out.textContent = shown = label;
    }

    function begin() { if (begun) return; begun = true; out.disabled = false; x.remove(); }

    function after() {
      if (s.got) { floats.push({ ...s.got, n: s.got.value, life: 0.8 }); opts.cue?.('pick'); }
      hud();
      if (s.over && !done) end();
    }

    function end() {
      done = true;
      const card = el('div', `pl-collect-end${s.caught || !s.bags ? ' bad' : ''}${s.caught ? ' late' : ''}`);
      card.setAttribute('role', 'status');
      card.append(el('b', '', s.caught ? L10.bust : s.bags ? L10.clean : L10.none), el('span', '', s.caught && s.bags > 1 ? L10.drop : L10.bags(s.bags)));
      root.append(card);
      out.remove();
      opts.cue?.(s.caught ? 'bad' : 'good');
      timer = setTimeout(() => finish({ bags: s.bags, caught: s.caught }), 1100);
      if (still) draw();
    }

    function loop(now) {
      raf = requestAnimationFrame(loop);
      const dt = Math.min(0.05, (now - last) / 1000 || 0);
      last = now;
      if (document.hidden) return;
      clock += dt;
      if (keys.size && !s.home && !done) {
        const a = (keys.has('ArrowUp') ? 1 : 0) - (keys.has('ArrowDown') ? 1 : 0), b = (keys.has('ArrowRight') ? 1 : 0) - (keys.has('ArrowLeft') ? 1 : 0);
        const du = wide ? b : a, dv = wide ? -a : b;
        s.target = du || dv ? { u: clamp(s.u + du * 12, 5, L - 4), v: clamp(s.v + dv * 12, -38, 38) } : null;
      }
      if (begun && !done) { step(s, dt); after(); }
      if (done) { if (!s.caught) flash += dt; else s.cop = Math.max(s.cop - 78 * dt, Math.min(s.cop, s.u + 15)); } // the patrol pulls up
      floats = floats.filter((f) => (f.life -= dt) > 0);
      draw();
    }

    // Reduced motion: every tap is one move, played at once; the clock stands still in between.
    function hop() {
      floats = [];
      for (let i = 0; i < 900 && !s.over && (s.home || s.target); i++) { step(s, 1 / 60); if (s.got) { floats.push({ ...s.got, n: s.got.value, life: 0.8 }); opts.cue?.('pick'); } }
      s.got = null;
      lightUp(s, s.t);
      for (const d of s.doors) if (!d.state && s.t >= d.open) d.state = 1;
      after(); draw();
    }

    const aim = (e) => {
      const b = cv.getBoundingClientRect(), p = back(e.clientX - b.left, e.clientY - b.top);
      if (Math.hypot(p.u - CAR.u, p.v - CAR.v) < 13 && s.bags) return leave();
      const d = s.doors.filter((d) => d.state === 1).map((d) => [Math.hypot(d.u - p.u, d.v - p.v), d]).sort((a, b) => a[0] - b[0])[0];
      if (still && (!d || d[0] > 22)) return;
      s.target = d && d[0] < (still ? 22 : 13) ? { u: d[1].u, v: d[1].v * 0.96 } : { u: clamp(p.u, 5, L - 4), v: clamp(p.v, -38, 38) };
      if (still) hop();
    };
    const leave = () => { if (!begun || done || s.home) return; s.home = true; if (still) hop(); };
    const on = [];
    const listen = (t, ev, fn) => { t.addEventListener(ev, fn); on.push(() => t.removeEventListener(ev, fn)); };
    listen(cv, 'pointerdown', (e) => { if (done || s.home) return; e.preventDefault(); held = true; begin(); cv.setPointerCapture?.(e.pointerId); aim(e); });
    listen(cv, 'pointermove', (e) => { if (held && !still && !done && !s.home) aim(e); });
    for (const ev of ['pointerup', 'pointercancel']) listen(cv, ev, () => (held = false));
    listen(out, 'click', leave);
    listen(x, 'click', () => { if (!begun) finish(null); });
    listen(window, 'keydown', (e) => {
      if (done) return;
      if (e.key === 'Escape') { begun ? leave() : finish(null); return e.preventDefault(); }
      if (e.key === ' ' || e.key === 'Enter') { if (document.activeElement === x) return; begun ? leave() : begin(); return e.preventDefault(); }
      if (!e.key.startsWith('Arrow')) return;
      e.preventDefault();
      begin();
      if (!still) return keys.add(e.key);
      const du = wide ? { ArrowRight: 1, ArrowLeft: -1 }[e.key] : { ArrowUp: 1, ArrowDown: -1 }[e.key], dv = wide ? { ArrowUp: -1, ArrowDown: 1 }[e.key] : { ArrowRight: 1, ArrowLeft: -1 }[e.key];
      const d = s.doors.filter((d) => d.state === 1 && (du ? (d.u - s.u) * du > 2 : (d.v - s.v) * dv > 2)).sort((a, b) => Math.hypot(a.u - s.u, a.v - s.v) - Math.hypot(b.u - s.u, b.v - s.v))[0];
      if (d && !s.home) { s.target = { u: d.u, v: d.v * 0.96 }; hop(); }
    });
    listen(window, 'keyup', (e) => { if (keys.delete(e.key) && !keys.size && !s.home) s.target = null; });
    listen(window, 'blur', () => { keys.clear(); held = false; });
    const ro = new ResizeObserver(size);
    ro.observe(root); ro.observe(top); // the header grows when the fonts arrive

    function finish(result) {
      if (live !== me) return;
      live = null;
      cancelAnimationFrame(raf); clearTimeout(timer); ro.disconnect(); on.forEach((f) => f()); root.remove();
      resolve(result);
    }
    const me = (live = { finish, state: s });
    size(); hud();
    if (still) draw(); else raf = requestAnimationFrame((t) => { last = t; loop(t); });
  });
}
