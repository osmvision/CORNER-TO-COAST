// Lay low: the lights are off, the Law is in the building. Hold to move, let go to freeze, cross three
// floors from shadow to shadow and reach the roof. Contract: play(host, opts) -> { seen: 0..3 } | null.

const FLOORS = 3;
const EDGE = 13; // the stairwells at both ends of a floor are safe
const HALF = 9; // half the width of the thing you hide behind
export const SPEED = 54;

const mulberry = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));

// ── The rules, without any drawing: also played by the test's simulated players ──

export function create({ heat = 0, level = 'medium', seed = 1 } = {}) {
  const r = mulberry(seed | 0), h = clamp(heat, 0, 100) / 100, hard = { easy: 0.86, medium: 1, hard: 1.13 }[level] ?? 1;
  const mids = Array.from({ length: FLOORS }, () => 42 + r() * 16);
  const s = { r, steady: hard < 1 ? 1 : hard > 1 ? 0.78 : 0.88, t: 0, floor: 0, q: 0, mids, climb: 0, safe: 0, seen: 0, hit: 0, exposed: 0, over: false, free: false, moving: false,
    beam: { x: 44, y: 0, to: 89, rest: 0, v: (47 + h * 12) * hard, r: (10 + h * 2) * (hard > 1 ? 1.05 : 1) },
    raids: [6.6, 11.8, 17].map((x) => (x * (1.06 - h * 0.14)) / (hard > 1 ? 1.07 : hard)), raid: 0 };
  return s;
}

/** Where you stand on the floor, 0 to 100 from the left. */
export const xAt = (s, q = s.q, floor = s.floor) => (floor % 2 ? 100 - q : q);
export const midAt = (s, floor = s.floor) => (floor % 2 ? 100 - s.mids[floor] : s.mids[floor]);
export const covered = (s, q = s.q) => q <= EDGE || q >= 100 - EDGE || Math.abs(q - s.mids[s.floor]) <= HALF;

export function step(s, dt, hold) {
  if (s.over) return;
  s.t += dt;
  s.hit = 0;
  const b = s.beam;
  b.y += clamp(s.floor - b.y, -2.4 * dt, 2.4 * dt);
  if (b.rest > 0) b.rest -= dt;
  else {
    const d = b.to - b.x, go = b.v * dt;
    if (Math.abs(d) > go) b.x += Math.sign(d) * go;
    else {
      b.x = b.to;
      const far = b.x > 50 ? 11 : 89;
      // Mostly end to end; sometimes it stops halfway and thinks about it.
      b.to = s.r() < s.steady ? far : 30 + s.r() * 40;
      b.rest = 0.25 + s.r() * 0.5;
    }
  }
  s.safe = Math.max(0, s.safe - dt);
  if (s.climb > 0) {
    s.climb -= dt;
    s.moving = true;
    if (s.climb <= 0) { s.floor++; s.q = 0; }
    return;
  }
  s.moving = !!hold;
  if (hold) s.q = Math.min(100, s.q + SPEED * dt);
  const raided = s.t >= s.raids[s.floor];
  if (raided) s.raid = Math.max(s.raid, s.floor + 1);
  const lit = !covered(s) && Math.abs(b.y - s.floor) < 0.35 && Math.abs(b.x - xAt(s)) < b.r;
  // Lying still in the open buys a breath before you're noticed.
  s.exposed = lit && !s.safe ? s.exposed + dt * (hold ? 1 : 0.4) : Math.max(0, s.exposed - dt * 2);
  if (s.exposed > 0.16 || (raided && s.q < 100 - EDGE)) {
    s.seen++;
    s.hit = raided ? 2 : 1;
    s.exposed = 0;
    s.safe = 1;
    if (s.seen >= 3) { s.over = true; return; }
    if (raided) s.q = 100;
  }
  if (s.q >= 100 - (raided ? EDGE : 3)) {
    if (s.floor === FLOORS - 1) s.over = s.free = true;
    else s.climb = 0.42;
  }
}

// ── The screen ──

const T9N = {
  en: { kicker: 'Lights out', how: 'Hold to move. Let go to freeze. Stay out of the light.', howStill: 'The arrow shows where the light goes. Run, or wait.',
    law: 'The Law', here: 'Your floor', close: 'Close', start: 'Hold to move', hold: 'Let go to freeze', run: 'Run', wait: 'Wait', seen: 'Seen!', roof: 'ROOF',
    free: 'Like a ghost', free1: 'Over the roofs', caught: 'Found', times: ['Nobody saw you', 'Seen once', 'Seen twice', 'They know your face'] },
  fr: { kicker: 'Lumières éteintes', how: 'Appuie pour avancer. Lâche pour te figer. Évite la lumière.', howStill: 'La flèche montre où va la lumière. Cours, ou attends.',
    law: 'La police', here: 'Ton étage', close: 'Fermer', start: 'Appuie pour avancer', hold: 'Lâche pour te figer', run: 'Courir', wait: 'Attendre', seen: 'Dans la lumière !', roof: 'TOIT',
    free: 'Comme un fantôme', free1: 'Par les toits', caught: 'La police !', times: ['Aucun témoin', 'Une fois dans la lumière', 'Deux fois dans la lumière', 'On connaît ton visage'] },
};

const CSS = `
.pl-hide{position:absolute;inset:0;overflow:hidden;background:#0c0b0a;color:var(--paper,#f6f1e3);font-family:var(--body,Georgia,serif);
 touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none}
.pl-hide canvas{position:absolute;inset:0;width:100%;height:100%;display:block}
.pl-hide-top{position:absolute;left:0;right:0;top:0;padding:calc(10px + env(safe-area-inset-top,0px)) 14px 10px;pointer-events:none;
 background:var(--ink,#121110);border-bottom:3px solid var(--paper,#f6f1e3)}
.pl-hide-top b{display:block;min-height:46px;font:900 1.375rem/1.1 var(--display,Georgia,serif);font-style:italic}
.pl-hide-top p{margin:0;font-size:.9375rem;line-height:1.3}
.pl-hide-x{position:absolute;right:6px;top:calc(6px + env(safe-area-inset-top,0px));width:48px;height:48px;border:0;background:none;
 color:var(--paper,#f6f1e3);font:400 1.75rem/1 var(--label,sans-serif);cursor:pointer}
.pl-hide-m{display:flex;align-items:center;gap:8px;margin-top:8px;font:800 .875rem/1 var(--label,sans-serif)}
.pl-hide-m i{position:relative;flex:1;height:14px;border:2px solid var(--paper,#f6f1e3);overflow:hidden}
.pl-hide-m i::before{content:"";position:absolute;inset:0;background:var(--red,#c8201a);transform-origin:0 0;transform:scaleX(var(--n,0))}
.pl-hide-m.hot{color:#ff9d8f}
.pl-hide-foot{position:absolute;left:50%;bottom:calc(12px + env(safe-area-inset-bottom,0px));transform:translateX(-50%);width:min(380px,calc(100% - 28px));display:flex;gap:12px}
.pl-hide-foot button{flex:1;min-height:56px;border:3px solid var(--ink,#121110);outline:3px solid var(--paper,#f6f1e3);background:var(--paper,#f6f1e3);color:var(--ink,#121110);
 font:900 1rem/1.15 var(--label,sans-serif);cursor:pointer;touch-action:none}
.pl-hide-foot button.on,.pl-hide-foot button.run{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-hide-end{position:absolute;left:50%;top:46%;transform:translate(-50%,-50%) rotate(-4deg);width:min(310px,80%);padding:16px 18px;text-align:center;
 background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:4px solid var(--ink,#121110);box-shadow:8px 8px 0 var(--ink,#121110)}
.pl-hide:not(.still) .pl-hide-end{animation:pl-hide-in .22s cubic-bezier(.2,1.3,.4,1)}
@keyframes pl-hide-in{from{transform:translate(-50%,-50%) rotate(-9deg) scale(1.5);opacity:0}}
.pl-hide-end b{display:block;font:900 2.25rem/1.02 var(--display,Georgia,serif);font-style:italic}
.pl-hide-end.bad b{color:var(--red-text,#9e1711)}
.pl-hide-end span{display:block;margin-top:6px;font:800 1.0625rem/1.25 var(--label,sans-serif)}
/* The top right corner belongs to the frame's own buttons. */
@media (min-width:640px){.pl-hide-top b{min-height:0}.pl-hide-top p{margin:2px 150px 0 0}}
@media (max-height:480px){.pl-hide-m{margin:6px 150px 0 0}.pl-hide-foot{bottom:8px}.pl-hide-foot button{min-height:48px}}
`;

let live = null;
export function stop() { live?.finish(null); }

export function play(host, opts = {}) {
  stop();
  return new Promise((resolve) => {
    if (!document.getElementById('pl-hide-css')) {
      const st = document.createElement('style');
      st.id = 'pl-hide-css';
      st.textContent = CSS;
      document.head.append(st);
    }
    const L10 = T9N[opts.lang === 'fr' ? 'fr' : 'en'], still = !!opts.still, s = create(opts);
    const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
    const root = el('div', `pl-hide${still ? ' still' : ''}`), cv = el('canvas'), top = el('div', 'pl-hide-top'), foot = el('div', 'pl-hide-foot');
    const how = el('p', '', still ? L10.howStill : L10.how), meter = el('div', 'pl-hide-m'), bar = el('i');
    const go = el('button', still ? 'run' : '', still ? L10.run : L10.start), wait = still ? el('button', '', L10.wait) : null, x = el('button', 'pl-hide-x', '\u00d7');
    x.setAttribute('aria-label', L10.close);
    cv.setAttribute('role', 'img');
    cv.setAttribute('aria-label', still ? L10.howStill : L10.how);
    meter.append(el('span', '', L10.law), bar, el('span', '', L10.here));
    top.append(el('b', '', opts.where || L10.kicker), how, meter);
    if (wait) foot.append(wait);
    foot.append(go);
    root.append(cv, top, x, foot);
    host.append(root);
    const g = cv.getContext('2d');
    let W = 0, H = 0, box, fh = 0, art = null, k = 1, dpr = 1, raf = 0, last = 0, begun = false, done = false, hold = false, clock = 0, shout = 0, timer = 0, face = 1;

    const X = (x) => box.x + (x / 100) * box.w;
    const ground = (f) => box.y + box.h - f * fh - 9; // the line you walk on

    function size() {
      const b = root.getBoundingClientRect();
      if (!b.width) return;
      dpr = Math.min(2, window.devicePixelRatio || 1);
      W = b.width; H = b.height;
      const head = top.offsetHeight, low = H < 480 ? 72 : 92, bw = Math.min(W - 12, 980), hh = Math.min(H - head - low, bw * 1.5);
      box = { x: (W - bw) / 2, y: head + 8 + (H - head - low - hh) / 2, w: bw, h: hh };
      fh = box.h / FLOORS;
      k = clamp(Math.min(fh / 175, bw / 340), 0.5, 1.4);
      cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr);
      art = {};
      for (const name of ['roomDark', 'roomLit', 'propDark', 'propLit']) {
        const c = document.createElement('canvas');
        c.width = cv.width; c.height = cv.height;
        const p = c.getContext('2d');
        p.setTransform(dpr, 0, 0, dpr, 0, 0);
        (name.startsWith('room') ? rooms : props)(p, name.endsWith('Lit'));
        art[name] = c;
      }
      draw();
    }

    function rooms(c, lit) {
      const wall = lit ? ['#e3d3a8', '#d9c69a', '#e6d9b6'] : ['#2a2620', '#24211c', '#2a2620'], line = lit ? '#121110' : '#4a443b', r = mulberry(7);
      for (let f = 0; f < FLOORS; f++) {
        const y1 = ground(f), y0 = y1 + 9 - fh;
        c.fillStyle = wall[f]; c.fillRect(box.x, y0, box.w, fh);
        // Wallpaper stripes, a dado, and windows with their blinds down.
        c.fillStyle = lit ? 'rgba(158,23,17,.13)' : 'rgba(246,241,227,.03)';
        for (let i = box.x; i < box.x + box.w; i += 15) c.fillRect(i, y0, 5, fh);
        c.fillStyle = lit ? '#a8895a' : '#1d1a16'; c.fillRect(box.x, y1 - fh * 0.2, box.w, fh * 0.2);
        c.fillStyle = line; c.fillRect(box.x, y1 - fh * 0.2 - 2, box.w, 3);
        for (const q of [27, 73]) {
          const w = Math.min(box.w * 0.15, 92), h = fh * 0.36, a = X(q) - w / 2, b = y0 + fh * 0.18;
          c.fillStyle = lit ? '#f6f1e3' : '#34454f'; c.fillRect(a, b, w, h);
          c.fillStyle = lit ? '#b9a988' : '#1b2328';
          for (let y = b + 3; y < b + h; y += 8) c.fillRect(a, y, w, 4.5);
          c.strokeStyle = line; c.lineWidth = 3; c.strokeRect(a, b, w, h);
        }
        // Stairwells: open doorways into the dark.
        for (const [a, b, up] of [[0, EDGE, f % 2 === 1], [100 - EDGE, 100, f % 2 === 0]]) {
          c.fillStyle = lit ? '#2c2823' : '#080706'; c.fillRect(X(a), y0 + fh * 0.12, X(b) - X(a), fh * 0.88 - 9);
          c.strokeStyle = lit ? '#121110' : '#4a443b'; c.lineWidth = 3; c.strokeRect(X(a), y0 + fh * 0.12, X(b) - X(a), fh * 0.88 - 9);
          if (up) {
            c.strokeStyle = lit ? '#8c8270' : '#6b6353'; c.lineWidth = 2.5; c.beginPath();
            const n = 5, w = (X(b) - X(a)) / n, dir = a ? 1 : -1, x0 = a ? X(a) : X(b), h = (fh * 0.7) / n;
            c.moveTo(x0, y1);
            for (let i = 0; i < n; i++) { c.lineTo(x0 + dir * i * w, y1 - (i + 1) * h); c.lineTo(x0 + dir * (i + 1) * w, y1 - (i + 1) * h); }
            c.stroke();
          }
        }
        c.fillStyle = lit ? '#121110' : '#000'; c.fillRect(box.x, y1, box.w, 9);
        c.fillStyle = lit ? '#121110' : '#2f2b26'; c.fillRect(box.x, y1, box.w, 2);
      }
      const w = Math.max(48, 46 * k), ex = X(100) - w - 3, ey = ground(2) + 9 - fh + 4;
      c.fillStyle = '#c8201a'; c.fillRect(ex, ey, w, 22); c.fillStyle = '#f6f1e3'; c.font = '900 14px "Libre Franklin",sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(L10.roof, ex + w / 2, ey + 12);
    }

    // What you hide behind: a crate stack, a wardrobe, a sofa on its end.
    function props(c, lit) {
      for (let f = 0; f < FLOORS; f++) {
        const w = (HALF * 2 * box.w) / 100 + 8, h = Math.min(fh * 0.56, 76 * k + 20), a = X(midAt(s, f)) - w / 2, b = ground(f) - h + 3;
        const fill = lit ? ['#9e6b34', '#6b3a2e', '#4d5a4a'][f] : '#12100e', line = lit ? '#121110' : '#7d7463';
        c.fillStyle = fill; c.strokeStyle = line; c.lineWidth = 2.5; c.lineJoin = 'round';
        c.fillRect(a, b, w, h); c.strokeRect(a, b, w, h);
        c.beginPath();
        if (f === 0) for (const o of [0, h / 2]) { c.rect(a + 5, b + o + 5, w - 10, h / 2 - 10); c.moveTo(a + 5, b + o + 5); c.lineTo(a + w - 5, b + o + h / 2 - 5); c.moveTo(a, b + h / 2); c.lineTo(a + w, b + h / 2); }
        else if (f === 1) { c.moveTo(a + w / 2, b); c.lineTo(a + w / 2, b + h); c.rect(a + w / 2 - 9, b + h * 0.45, 4, 12); c.rect(a + w / 2 + 5, b + h * 0.45, 4, 12); }
        else { for (let i = 1; i < 4; i++) { c.moveTo(a, b + (h * i) / 4); c.lineTo(a + w, b + (h * i) / 4); } c.rect(a + w / 2 - 5, b + h * 0.09, 10, 5); }
        c.stroke();
      }
    }

    function figure() {
      const climb = s.climb > 0 ? 1 - s.climb / 0.42 : 0, f = s.floor, dir = f % 2 ? -1 : 1, hid = covered(s) && !climb;
      const a = X(xAt(s, clamp(s.q, 4, 96))) , b = ground(f) - climb * fh * 0.86, run = s.moving && !still, st = run ? Math.sin(clock * 17) : 0.35;
      const low = !s.moving && !hid && begun; // flat against the floor, in the open
      face = dir;
      const bad = shout > 0 && !still ? Math.sin(clock * 50) * 3 : 0, q = 1.62 * k;
      if (!begun) { g.fillStyle = '#ffd678'; for (let i = 0; i < 3; i++) { const u = a + (26 + i * 13) * k; g.globalAlpha = still ? 1 : 0.35 + 0.65 * Math.max(0, Math.sin(clock * 5 - i)); g.beginPath(); g.moveTo(u, b - 32 * k); g.lineTo(u + 8 * k, b - 24 * k); g.lineTo(u, b - 16 * k); g.fill(); } g.globalAlpha = 1; }
      g.save(); g.translate(a + bad, b); g.scale(q * face, q * (low ? 0.62 : 1));
      const legs = () => { g.beginPath(); g.moveTo(-2, -14); g.lineTo(-2 - st * 8, -1); g.moveTo(2, -14); g.lineTo(2 + st * 8, -1); g.stroke(); };
      const body = (o, fill) => {
        g.fillStyle = g.strokeStyle = fill; g.lineWidth = 5 + o * 2; g.lineCap = 'round'; legs();
        g.beginPath(); g.roundRect(-7 - o, -31 - o, 14 + o * 2, 19 + o * 2, 5); g.fill();
        g.beginPath(); g.arc(2, -37, 6.5 + o, 0, 7); g.fill();
      };
      const cl = lightOn();
      const plain = cl || shout > 0;
      body(2.4, plain ? '#f6f1e3' : '#c9bfa6'); body(0, '#121110');
      { g.fillStyle = plain ? '#c8201a' : '#8f1b16'; g.beginPath(); g.roundRect(-7, -31, 14, 19, 5); g.fill(); g.fillStyle = plain ? '#d9a877' : '#8a6b4c'; g.beginPath(); g.arc(2, -37, 6.2, 0, 7); g.fill(); }
      g.fillStyle = '#121110'; g.beginPath(); g.arc(2, -39, 6.8, Math.PI, 0); g.fill(); g.fillRect(2, -40, 10, 2.6);
      g.fillStyle = '#f6f1e3'; g.fillRect(4, -37.5, 3, 2.4);
      g.restore();
    }

    const lightOn = () => !covered(s) && Math.abs(s.beam.y - s.floor) < 0.35 && Math.abs(s.beam.x - xAt(s)) < s.beam.r;
    const layer = (name) => { g.save(); g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(art[name], 0, 0); g.restore(); };

    function disc() {
      const b = s.beam, x = X(b.x), y = ground(b.y) - fh * 0.36, rx = (b.r * box.w) / 100, ry = fh * 0.44;
      return { x, y, rx, ry };
    }
    const lamp = (d, grow = 0) => { g.beginPath(); g.ellipse(d.x, d.y, d.rx + grow, d.ry + grow, 0, 0, 7); };
    const raided = () => { for (let f = 0; f < s.raid; f++) g.rect(box.x, ground(f) + 9 - fh, box.w, fh); };

    function draw() {
      if (!art) return;
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.fillStyle = '#0c0b0a'; g.fillRect(0, 0, W, H);
      layer('roomDark');
      const d = disc();
      const show = !still || !begun || s.climb <= 0;
      if (show) {
        // The torch, from the street up to the window it is searching.
        g.fillStyle = 'rgba(255,236,170,.10)'; g.beginPath(); g.moveTo(W / 2, H); g.lineTo(d.x - d.rx, d.y); g.lineTo(d.x + d.rx, d.y); g.closePath(); g.fill();
        g.save(); lamp(d); g.clip(); layer('roomLit'); g.fillStyle = 'rgba(255,214,120,.22)'; g.fillRect(d.x - d.rx, d.y - d.ry, d.rx * 2, d.ry * 2); g.restore();
      }
      if (s.raid) { g.save(); g.beginPath(); raided(); g.clip(); layer('roomLit'); g.restore(); }
      if (!s.free || !done) figure();
      layer('propDark');
      if (show) {
        g.save(); lamp(d); g.clip(); layer('propLit');
        // The blinds cut the light into slats.
        g.fillStyle = 'rgba(18,17,16,.20)'; for (let y = Math.floor((d.y - d.ry) / 13) * 13; y < d.y + d.ry; y += 13) g.fillRect(d.x - d.rx, y, d.rx * 2, 4);
        g.restore();
        lamp(d); g.lineWidth = 3; g.strokeStyle = '#ffe9a8'; g.stroke();
      }
      if (still && show) arrow(d);
      if (s.raid) { g.save(); g.beginPath(); raided(); g.clip(); layer('propLit'); g.restore(); for (let f = 0; f < s.raid; f++) law(f); }
      coming();
      // Hiding: only your eyes.
      if (covered(s) && s.climb <= 0 && !done && Math.abs(s.q - s.mids[s.floor]) <= HALF) {
        const a = X(xAt(s)), b = ground(s.floor) - 42 * k, blink = still || clock % 2.4 > 0.12 ? 1 : 0.15;
        g.fillStyle = '#f6f1e3'; for (const o of [-5, 5]) { g.beginPath(); g.ellipse(a + o * k, b, 3.6 * k, 4.6 * k * blink, 0, 0, 7); g.fill(); }
        g.fillStyle = '#121110'; const look = clamp((s.beam.x - xAt(s)) / 16, -1, 1) * 1.6 * k; for (const o of [-5, 5]) { g.beginPath(); g.arc(a + o * k + look, b, 1.8 * k * blink, 0, 7); g.fill(); }
      }
      if (shout > 0) {
        const b = Math.max(box.y + 26, ground(s.floor) - fh * 0.72);
        g.save(); g.font = 'italic 900 26px "Playfair Display",Georgia,serif'; g.textAlign = 'center'; g.textBaseline = 'middle';
        const w = g.measureText(L10.seen).width + 26; g.translate(clamp(X(xAt(s)), w / 2 + 8, W - w / 2 - 12), b); g.rotate(-0.07); g.fillStyle = '#121110'; g.fillRect(-w / 2 + 5, -20 + 5, w, 42); g.fillStyle = '#c8201a'; g.fillRect(-w / 2, -20, w, 42); g.fillStyle = '#f6f1e3'; g.fillText(L10.seen, 0, 2); g.restore();
      }
    }

    function arrow(d) {
      const b = s.beam, dir = Math.sign(b.to - b.x) || 1, a = d.x + dir * (d.rx + 13);
      g.fillStyle = '#ffd678'; g.strokeStyle = '#121110'; g.lineWidth = 3; g.beginPath(); g.moveTo(a + dir * 15, d.y); g.lineTo(a - dir * 5, d.y - 13); g.lineTo(a - dir * 5, d.y + 13); g.closePath(); g.stroke(); g.fill();
    }

    // Two of them, in the light of a floor they've taken.
    function law(f) {
      const side = f % 2 ? 100 : 0;
      for (const o of [17, 26]) {
        const a = X(side ? side - o : o), b = ground(f), q = 1.5 * k;
        g.save(); g.translate(a, b); g.scale(q, q); g.fillStyle = '#121110'; g.beginPath(); g.roundRect(-9, -36, 18, 36, 4); g.fill(); g.beginPath(); g.arc(0, -42, 6.5, 0, 7); g.fill(); g.fillRect(-9, -47, 18, 4); g.fillRect(-7, -51, 14, 5); g.fillStyle = '#ffd678'; g.fillRect(-2, -30, 4, 4); g.restore();
      }
    }

    // Light under the door behind you, a little more each second.
    function coming() {
      const n = near();
      if (n < 0.6 || s.raid > s.floor || done) return;
      const left = s.floor % 2 === 0, a = left ? X(0) : X(100 - EDGE), y = ground(s.floor), h = fh * 0.8 * ((n - 0.6) / 0.4);
      g.fillStyle = `rgba(200,32,26,${still ? 0.6 : 0.45 + 0.3 * Math.sin(clock * 14)})`; g.fillRect(a, y - h, X(EDGE) - X(0), h);
    }
    const near = () => { const f = s.floor, from = f ? s.raids[f - 1] : 0; return clamp((s.t - from) / (s.raids[f] - from), 0, 1); };

    function hud() {
      const n = near();
      bar.style.setProperty('--n', n.toFixed(3));
      meter.classList.toggle('hot', n > 0.7);
    }

    function begin() { if (begun) return; begun = true; x.remove(); }

    function after() {
      if (s.hit) { shout = 0.75; opts.cue?.('bad'); }
      hud();
      if (s.over && !done) end();
    }

    function end() {
      done = true;
      hold = false;
      const card = el('div', `pl-hide-end${s.free ? '' : ' bad'}`);
      card.setAttribute('role', 'status');
      card.append(el('b', '', !s.free ? L10.caught : s.seen ? L10.free1 : L10.free), el('span', '', L10.times[s.seen]));
      root.append(card);
      foot.remove();
      if (s.free) opts.cue?.('good');
      timer = setTimeout(() => finish({ seen: s.seen }), 1100);
      if (still) draw();
    }

    function loop(now) {
      raf = requestAnimationFrame(loop);
      const dt = Math.min(0.05, (now - last) / 1000 || 0);
      last = now;
      if (document.hidden) return;
      clock += dt;
      shout = Math.max(0, shout - dt);
      if (begun && !done) { step(s, dt, hold); after(); }
      draw();
    }

    // Reduced motion: a run to the next shadow or a short wait, then the clock stands still again.
    function turn(run) {
      if (done) return;
      begin();
      shout = 0;
      const from = s.floor, seen = s.seen, aimed = s.q < s.mids[from] - HALF ? s.mids[from] : 100;
      for (let i = 0; i < 600 && !s.over; i++) {
        step(s, 1 / 60, run && s.climb <= 0);
        if (s.hit) { shout = 1; opts.cue?.('bad'); }
        if (run ? s.floor !== from || (aimed < 100 && s.q >= aimed) || (s.seen > seen && covered(s) && s.climb <= 0) : i >= 26) break;
      }
      hud();
      if (s.over) end();
      draw();
    }

    const on = [];
    const listen = (t, ev, fn) => { t.addEventListener(ev, fn); on.push(() => t.removeEventListener(ev, fn)); };
    const press = (v) => { if (done) return; if (v) begin(); hold = v; go.classList.toggle('on', v); go.textContent = v ? L10.hold : L10.start; };
    if (still) { listen(go, 'click', () => turn(true)); listen(wait, 'click', () => turn(false)); }
    else {
      for (const t of [cv, go]) listen(t, 'pointerdown', (e) => { e.preventDefault(); t.setPointerCapture?.(e.pointerId); press(true); });
      for (const ev of ['pointerup', 'pointercancel']) listen(window, ev, () => press(false));
    }
    listen(root, 'contextmenu', (e) => e.preventDefault());
    listen(x, 'click', () => { if (!begun) finish(null); });
    const RUN = [' ', 'Enter', 'ArrowRight', 'ArrowUp'];
    listen(window, 'keydown', (e) => {
      if (done) return;
      if (e.key === 'Escape') { if (!begun) finish(null); return e.preventDefault(); }
      if (document.activeElement === x && (e.key === ' ' || e.key === 'Enter')) return;
      if (still) { if (document.activeElement === wait && RUN.slice(0, 2).includes(e.key)) return; if (RUN.includes(e.key) && !e.repeat) { e.preventDefault(); turn(true); } else if (e.key.startsWith('Arrow')) { e.preventDefault(); turn(false); } return; }
      if (RUN.includes(e.key)) { e.preventDefault(); if (!e.repeat) press(true); }
    });
    listen(window, 'keyup', (e) => { if (!still && RUN.includes(e.key)) { e.preventDefault(); press(false); } });
    listen(window, 'blur', () => press(false));
    listen(document, 'visibilitychange', () => { if (document.hidden) press(false); });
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
    if (!still) raf = requestAnimationFrame((t) => { last = t; loop(t); });
  });
}
