// Buy a corner: hold to lay bills on the counter, let go to offer. They have a figure in mind and won't say it.
// Their mouth can lie; their hand never does. Contract:
// play(host, opts) -> { outcome: 'won' | 'backed' | 'lost', paid: 0 | 50..200, edge: 0..3 } | null.

import BODIES, { HAND } from '../../cast/body/parts.js';
import { bodyOf, bust, cast, portrait, shapes } from './puppet.js';

// ── The rules, without any drawing: also played by the test's simulated players ──

export const OFFERS = 3;
const LEVELS = {
  easy: { fast: 0.88, lie: -0.12, far: 0.9, calm: 0.08 },
  medium: { fast: 1, lie: 0, far: 1, calm: 0 },
  hard: { fast: 1.12, lie: 0.1, far: 1.12, calm: -0.07 },
};

const mulberry = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));

/** Money is counted in percent of the asking price: `pile` on the counter, `figure` in their head. */
export function create({ seed = 1, odds = 50, level = 'medium', price = 100, cash = Infinity } = {}) {
  const r = mulberry(seed | 0), lv = LEVELS[level] || LEVELS.medium, sour = 1 - clamp(odds, 0, 100) / 100;
  const low = 55 + sour * 14, high = Math.min(130, 90 + sour * 57);
  const figure = Math.round(low + r() ** 1.3 * (high - low));
  // Now and then the mouth sings too early, or plays hard to get after the hand has given in.
  const lies = r() < clamp(0.2 + sour * 0.7 + lv.lie, 0.05, 0.85), early = r() < 0.65;
  const talk = figure + (lies ? (early ? -1 : 1) * (12 + r() * 16) : -3);
  return {
    figure, talk, cap: clamp(Math.floor((cash / price) * 100) || 0, 50, 200), pile: 0, held: 0, hold: false, wait: 0, begun: false,
    patience: Math.min(1, 1 - sour * 0.7 + lv.calm), melt: 0.025 + sour * 0.045, sting: 0.05 + sour * 2.6, far: (18 + sour * 40) * lv.far, fast: lv.fast,
    offers: 0, gap: 0, warned: false, outcome: null,
  };
}

export const laid = (s) => Math.round(s.pile);
/** How far their hand has come: 0 at home, 1 with the fingers on the bills. This is the truth. */
export const reach = (s) => clamp(1 - (s.figure - s.pile) / s.far, 0, 1);
/** What their mouth says: 0 cold, 1 warm, 2 sold. This may be a lie. */
export const mouth = (s) => (s.pile >= s.talk ? 2 : s.pile >= s.talk - 22 ? 1 : 0);

export function press(s) {
  if (s.outcome) return;
  s.hold = s.begun = true;
  s.held = 0;
}

/** Lets go without offering: the page lost the finger, the player did not mean it. */
export const drop = (s) => { s.hold = false; };

/** Lets go: whatever is on the counter is the offer. Says 'won', 'low', 'lost', 'backed',
 *  'short' for a first tap that was never held, or null when no bill was laid. */
export function offer(s) {
  if (!s.hold || s.outcome) return null;
  s.hold = false;
  if (!s.held) return null;
  // A first tap that was not held yet is a question, not an offer. Once.
  if (!s.offers && !s.warned && s.held < 0.2) { s.warned = true; return 'short'; }
  s.offers++;
  s.gap = s.figure - laid(s);
  if (s.gap <= 0) return (s.outcome = 'won');
  s.patience -= 1 / OFFERS + (s.gap / 100) * s.sting;
  // The first no is never the last word.
  if (s.offers === 1) s.patience = Math.max(0.15, s.patience);
  s.wait = 0.9;
  // All your money is on the counter and it is not enough: no deal, and no harm.
  if (laid(s) >= s.cap) s.outcome = 'backed';
  else if (s.patience <= 0.02 || s.offers >= OFFERS) s.outcome = 'lost';
  return s.outcome || 'low';
}

/** One moment later. Says what `offer` says when the pockets are empty and the offer makes itself. */
export function step(s, dt) {
  if (!s.begun || s.outcome) return null;
  if (s.wait > 0) { s.wait -= dt; return null; }
  if (s.hold) {
    s.held += dt;
    s.pile = Math.min(s.cap, s.pile + Math.min(56, 5 + 8.2 * s.held) * s.fast * dt);
    return s.pile >= s.cap ? offer(s) : null;
  }
  s.patience -= s.melt * dt;
  if (s.patience > 0) return null;
  return (s.outcome = 'lost');
}

/** Money in the hand again. */
export const walk = (s) => { if (!s.outcome) s.outcome = 'backed'; };

export function result(s) {
  const won = s.outcome === 'won', over = -s.gap;
  return { outcome: s.outcome, paid: won ? clamp(laid(s), 50, 200) : 0, edge: !won ? 0 : over <= 5 ? 3 : over <= 13 ? 2 : over <= 26 ? 1 : 0 };
}

// ── The screen ──

const T9N = {
  en: {
    asks: (who, m) => (who ? `${who} asks ${m}` : `They ask ${m}`), pocket: 'In your pocket:',
    go: 'Hold to lay bills', on: 'Let go to offer', walk: 'Walk away', patience: 'Patience',
    how: 'Hold to lay bills. Let go to offer. Watch the hand, not the mouth.', start: 'Hold to lay bills. Let go to offer.',
    watch: 'Fingers on the bills: let go.', short: 'Keep your finger down. The bills go down one by one.',
    hello: 'Show me your money.', mouth: ['Is that a joke?', 'Keep going…', 'Now we’re talking.'], no: ['Get that off my counter.', 'I said more.', 'You’re close.'],
    low: ['Way too low.', 'Too low.', 'Just a few bills short.'], last: 'Last chance: add more, or walk away.', more: 'Add to it.',
    won: 'The corner is yours', backed: 'You walk away', lost: 'No deal',
    paid: (m, f) => `You paid ${m}. ${f} was enough.`, sharp: (m) => `You paid ${m}. Not a dollar too much.`,
    kept: 'Your money stays in your pocket.', broke: 'It was all you had. You take it back.', half: (m) => `They ran out of patience, and they keep ${m}.`,
  },
  fr: {
    asks: (who, m) => (who ? `${who} demande ${m}` : `On te demande ${m}`), pocket: 'Dans ta poche\u00a0:',
    go: 'Appuie pour payer', on: 'Lâche pour proposer', walk: 'Partir', patience: 'Patience',
    how: 'Appuie pour payer, lâche pour proposer. Regarde la main, pas la bouche.', start: 'Appuie pour payer, lâche pour proposer.',
    watch: 'Les doigts sur les billets\u00a0: lâche.', short: 'Garde le doigt appuyé. Les billets tombent un par un.',
    hello: 'Montre ton argent.', mouth: ['C’est une blague\u00a0?', 'Continue…', 'Là, on se comprend.'], no: ['Enlève ça de mon comptoir.', 'J’ai dit plus.', 'Tu y es presque.'],
    low: ['Beaucoup trop bas.', 'Trop bas.', 'À quelques billets près.'], last: 'Dernière chance\u00a0: rajoute, ou va-t’en.', more: 'Rajoute.',
    won: 'Le coin est à\u00a0toi', backed: 'Tu t’en vas', lost: 'Affaire ratée',
    paid: (m, f) => `Tu as payé ${m}. ${f} suffisaient.`, sharp: (m) => `Tu as payé ${m}. Pas un dollar de trop.`,
    kept: 'Ton argent reste dans ta poche.', broke: 'C’était tout ce que tu avais. Tu le reprends.', half: (m) => `Plus de patience, et on te garde ${m}.`,
  },
};

const CSS = `
.pl-haggle{position:absolute;inset:0;overflow:hidden;background:var(--ink,#121110);color:var(--paper,#f6f1e3);font:400 16px/1.3 var(--body,Georgia,serif);
 touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;cursor:pointer}
.pl-haggle *{box-sizing:border-box}
.pl-haggle canvas{position:absolute;inset:0;width:100%;height:100%;display:block}
.pl-haggle-top{position:absolute;left:0;right:0;top:0;padding:calc(8px + env(safe-area-inset-top,0px)) 132px 0 10px;pointer-events:none}
.pl-haggle-sign{max-width:460px;min-height:54px;display:flex;align-items:center;gap:9px;padding:5px 11px 5px 9px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-bottom:5px solid var(--gang)}
.pl-haggle-sign img{width:38px;height:38px;flex:none}
.pl-haggle-sign b{display:block;font:italic 900 19px/1.05 var(--display,Georgia,serif);overflow-wrap:anywhere}
.pl-haggle-sign span{display:block;margin-top:2px;font:800 15px/1.15 var(--label,sans-serif)}
.pl-haggle-talk{position:absolute;margin:0;padding:9px 12px 10px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:3px solid var(--ink,#121110);
 font:italic 900 16px/1.12 var(--display,Georgia,serif);text-wrap:balance;pointer-events:none}
.pl-haggle-talk::after{content:"";position:absolute;right:-13px;top:calc(50% - 8px);border:8px solid transparent;border-left:13px solid var(--paper,#f6f1e3);border-right:0}
.pl-haggle:not(.still) .pl-haggle-talk.pop{animation:pl-haggle-pop .16s ease-out}
@keyframes pl-haggle-pop{from{transform:scale(.86)}}
.pl-haggle-low{position:absolute;left:50%;bottom:0;transform:translateX(-50%);width:100%;max-width:560px;padding:8px 12px calc(12px + env(safe-area-inset-bottom,0px));display:grid;gap:9px}
.pl-haggle-say{margin:0;min-height:42px;display:grid;place-items:center;text-align:center;font-size:16px;line-height:1.28;text-wrap:balance}
.pl-haggle-say.bad{color:#ffb3a8}
.pl-haggle-say.good{color:#ffd98a}
.pl-haggle-cig{display:flex;align-items:center;gap:9px;font:800 14px/1 var(--label,sans-serif)}
.pl-haggle-cig i{position:relative;flex:1;height:15px;overflow:hidden;border-radius:2px;background:linear-gradient(90deg,#c98a4b 34px,rgba(246,241,227,.17) 34px)}
.pl-haggle-cig u{position:absolute;inset:0 0 0 34px;overflow:hidden}
.pl-haggle-cig s{position:absolute;inset:0;background:var(--paper,#f6f1e3);border-right:9px solid var(--red,#c8201a)}
.pl-haggle-cig.short{color:#ff9d8f}
.pl-haggle-row{display:grid;grid-template-columns:auto minmax(0,1fr);gap:9px}
.pl-haggle .pl-haggle-row button{min-height:58px;margin:0;padding:4px 14px;border:3px solid var(--paper,#f6f1e3);border-radius:0;box-shadow:none;font:900 16px/1.1 var(--label,sans-serif);letter-spacing:0;text-transform:none;cursor:pointer;touch-action:none}
.pl-haggle .pl-haggle-go,.pl-haggle .pl-haggle-go:hover,.pl-haggle .pl-haggle-go:active{background:var(--paper,#f6f1e3);color:var(--ink,#121110);transform:none}
.pl-haggle .pl-haggle-go.on,.pl-haggle .pl-haggle-go.on:hover{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-haggle .pl-haggle-walk,.pl-haggle .pl-haggle-walk:hover,.pl-haggle .pl-haggle-walk:active{background:var(--ink,#121110);color:var(--paper,#f6f1e3);transform:none}
.pl-haggle-go b,.pl-haggle-go small{display:block;font:inherit}
.pl-haggle .pl-haggle-go small{margin-top:3px;font-size:13px;font-weight:700}
.pl-haggle button:focus-visible{outline:3px solid #ffd98a;outline-offset:2px}
.pl-haggle-end{position:absolute;left:50%;width:min(88%,430px);transform:translate(-50%,-50%) rotate(-3deg);padding:13px 16px 15px;text-align:center;text-wrap:balance;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:3px solid var(--ink,#121110);box-shadow:8px 8px 0 var(--ink,#121110)}
.pl-haggle-end.won{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-haggle:not(.still) .pl-haggle-end{animation:pl-haggle-slam .28s cubic-bezier(.2,1.4,.4,1)}
@keyframes pl-haggle-slam{from{opacity:0;transform:translate(-50%,-50%) rotate(-9deg) scale(1.8)}}
.pl-haggle-end b{display:block;font:italic 900 32px/1.02 var(--display,Georgia,serif)}
.pl-haggle-end span{display:block;margin-top:7px;font:700 17px/1.25 var(--label,sans-serif)}
@media (max-height:480px){
 .pl-haggle-low{max-width:900px;grid-template-columns:minmax(0,1fr) minmax(330px,46%);column-gap:14px;row-gap:5px;padding-top:4px;padding-bottom:8px;align-items:center}
 .pl-haggle-say{min-height:40px;font-size:15px}.pl-haggle-row{grid-area:1/2/3/3}.pl-haggle-sign{min-height:46px;padding-top:3px;padding-bottom:3px}
 .pl-haggle-talk{padding:6px 10px 7px}
}
`;

const BILLS = 60;
const GRIP = 1.2; // how big the hands are: they are what you read
const HOME = 98; // where their hand rests, right of the middle
const PILE = -62; // where the bills go, left of it

let live = null;

/** Closes the game at once. Money already on the counter goes back in the pocket: that is walking away. */
export function stop() { live?.leave(); }

export function play(host, opts = {}) {
  stop();
  return new Promise((resolve) => {
    if (!document.getElementById('pl-haggle-css')) {
      const st = document.createElement('style');
      st.id = 'pl-haggle-css';
      st.textContent = CSS;
      document.head.append(st);
    }
    const fr = opts.lang === 'fr', w = fr ? T9N.fr : T9N.en, still = !!opts.still;
    const price = Math.max(1, Math.round(opts.price) || 100), cash = Math.max(price, Math.floor(opts.cash) || price);
    const s = create({ ...opts, price, cash });
    const cue = (n) => { try { opts.cue?.(n); } catch { /* sound is a bonus */ } };
    const money = (n) => { const d = String(n).replace(/\B(?=(\d{3})+$)/g, fr ? '\u00a0' : ','); return fr ? `${d}\u00a0$` : `$${d}`; };
    const worth = (percent) => Math.floor((price * percent) / 100);
    const gang = opts.holder?.color || '#6d6a63';
    const INK = '#121110', PAPER = '#f6f1e3', RED = '#c8201a', WALL = '#cdbf9c';

    const root = document.createElement('div');
    root.className = `pl-haggle${still ? ' still' : ''}`;
    root.style.setProperty('--gang', gang);
    root.innerHTML = `<canvas aria-hidden="true"></canvas>
      <div class="pl-haggle-top"><div class="pl-haggle-sign"><div><b></b><span></span></div></div></div>
      <p class="pl-haggle-talk"></p>
      <div class="pl-haggle-low">
        <p class="pl-haggle-say" role="status"></p>
        <div class="pl-haggle-cig"><span>${w.patience}</span><i><u><s></s></u></i></div>
        <div class="pl-haggle-row"><button type="button" class="pl-haggle-walk">${w.walk}</button><button type="button" class="pl-haggle-go"><b></b><small></small></button></div>
      </div>`;
    const $ = (q) => root.querySelector(`.pl-haggle-${q}`);
    const cv = root.firstElementChild, c = cv.getContext('2d');
    const top = $('top'), low = $('low'), talk = $('talk'), go = $('go'), walkAway = $('walk'), cig = $('cig'), ash = cig.querySelector('s');
    const put = (e, text) => { if (e.textContent !== text) e.textContent = text; };
    $('sign').querySelector('b').textContent = opts.name || opts.title || '';
    $('sign').querySelector('span').textContent = w.asks(opts.who?.name, money(price));
    if (opts.holder?.logo) {
      const im = new Image();
      im.src = /[/.]/.test(opts.holder.logo) ? opts.holder.logo : `/logos/${opts.holder.logo}.svg`;
      im.alt = '';
      im.onerror = () => im.remove();
      $('sign').prepend(im);
    }
    const say = (text, tone = '') => { put($('say'), text); $('say').className = `pl-haggle-say ${tone}`; };
    const speak = (text) => {
      if (talk.textContent === text) return;
      talk.textContent = text;
      talk.classList.remove('pop');
      void talk.offsetWidth; // starts the pop again
      talk.classList.add('pop');
      nod = 0;
    };

    // ── What the picture is drawn from ──
    let W = 0, H = 0, y0 = 0, y1 = 0, k = 1, cx = 0, yC = 0, yF = 0, wall = null;
    let clock = 0, last = 0, raf = 0, ending = 0, over = false;
    let count = 0, hand = 0, lean = 0, beat = 0, shake = 0, back = 9, dealt = 0, bill = 0;
    let skin = 'rgb(216,176,136)', sleeve = gang, face = null, gone = false, hands = null, nod = 9;
    const r = mulberry((opts.seed | 0) ^ 0x51f);
    const bills = Array.from({ length: BILLS }, () => ({ x: (r() - 0.5) * 30, y: (r() - 0.5) * 9, a: (r() - 0.5) * 0.5 }));

    // Whoever asks for the money has a face. Without a name of their own, it is somebody from the street.
    const people = cast(opts), rgb = (v) => `rgb(${v.join()})`, you = BODIES[people.you];
    const url = opts.who?.face ? (/[/.]/.test(opts.who.face) ? opts.who.face : portrait(opts.who.face)) : portrait(people.them);
    const show = (src, last) => {
      const im = new Image(), own = BODIES[bodyOf(src)];
      im.onload = () => { face = im; if (own) [skin, sleeve] = [rgb(own.skin), rgb(own.sleeve)]; else dress(im); draw(); };
      im.onerror = () => { if (last) { gone = true; draw(); } else show(portrait(people.them), true); };
      im.src = src;
    };
    show(url);
    shapes('/cast/body/hand.webp').then((h) => { hands = h; draw(); });
    // The hand on the counter belongs to the portrait: same skin, same sleeve.
    function dress(im) {
      const n = 48, p = document.createElement('canvas');
      p.width = p.height = n;
      const g = p.getContext('2d', { willReadFrequently: true });
      g.drawImage(im, 0, 0, n, n);
      const pick = (x, y, lit, ok) => {
        const all = [];
        for (let i = -4; i <= 4; i++) for (let j = -4; j <= 4; j++) {
          const [a, b, d, o] = g.getImageData(Math.round(x * n) + i, Math.round(y * n) + j, 1, 1).data;
          if (o > 250 && ok(a, b, d)) all.push([a, b, d]);
        }
        all.sort((a, b) => a[0] + a[1] + a[2] - b[0] - b[1] - b[2]);
        return all.length > 5 ? `rgb(${all[Math.floor(all.length * lit)].join()})` : null;
      };
      skin = pick(0.42, 0.38, 0.75, (a, b, d) => a > d + 12 && a > 45) || skin;
      sleeve = pick(0.62, 0.9, 0.5, (a, b, d) => a + b + d > 70) || '#2b2523';
    }

    function size() {
      W = root.clientWidth; H = root.clientHeight;
      if (!W || !H) return;
      const d = Math.min(2, window.devicePixelRatio || 1);
      cv.width = W * d; cv.height = H * d;
      c.setTransform(d, 0, 0, d, 0, 0);
      y0 = top.offsetHeight; y1 = low.offsetTop;
      const h = y1 - y0;
      k = Math.min(W / 360, h / 340, 2);
      cx = W / 2;
      yC = y0 + h * 0.54; yF = y1 - 6;
      const right = Math.min(W - 176 * k, cx + 4 * k);
      talk.style.right = `${W - right}px`;
      talk.style.fontSize = `${Math.round(clamp(k * 16, 16, 26))}px`;
      talk.style.maxWidth = `${Math.min(right - 12, 280)}px`;
      talk.style.top = `${y0 + Math.max(10, h * 0.13)}px`;
      paint(d);
      draw();
    }

    // The wall in the lamplight, the night around it and the counter: painted once.
    function paint(d) {
      wall = document.createElement('canvas');
      wall.width = cv.width; wall.height = cv.height;
      const b = wall.getContext('2d');
      b.scale(d, d);
      b.fillStyle = WALL; b.fillRect(0, 0, W, yC);
      b.strokeStyle = 'rgba(18,17,16,.14)'; b.lineWidth = 1.5; b.beginPath();
      for (let y = y0 % 17, n = 0; y < yC; y += 17, n++) {
        b.moveTo(0, y); b.lineTo(W, y);
        for (let x = n % 2 ? 0 : 21; x < W; x += 42) if ((x * 7 + n * 13) % 5 < 3) { b.moveTo(x, y); b.lineTo(x, y + 17); }
      }
      b.stroke();
      const lx = cx + 40 * k, ly = yC - 80 * k, lr = 120 * k;
      b.fillStyle = INK;
      for (let y = 0; y < yC + 6; y += 6) for (let x = (y / 6) % 2 ? 3 : 0; x < W + 6; x += 6) {
        const e = (Math.hypot((x - lx) * 0.8, y - ly) - lr) / (lr * 0.6);
        if (e > 0) { b.beginPath(); b.arc(x, y, Math.min(4.9, e * 5), 0, 7); b.fill(); }
      }
      // The counter: wood grain, a lit edge, and its dark front under the buttons.
      b.fillStyle = '#e4d8b9'; b.fillRect(0, yC, W, yF - yC);
      b.strokeStyle = 'rgba(18,17,16,.16)'; b.lineWidth = 1.5; b.beginPath();
      for (let y = yC + 15, n = 0; y < yF - 6; y += 13 + n * 2, n++) for (let x = -((n * 67) % 120); x < W; x += 190) { b.moveTo(x, y); b.lineTo(x + 130, y); }
      b.stroke();
      b.fillStyle = INK; b.fillRect(0, yC - 4, W, 5); b.fillRect(0, yF, W, H - yF);
    }

    // A flat hand on the counter. (x, y) is the tip of the middle finger; it points left, or right when dir is -1.
    function palm(x, y, dir, from, lifts, cloth, tone, band = PAPER) {
      if (!hands) return;
      const sx = ((x - from[0]) * dir) / k / GRIP, sy = (from[1] - y) / k / GRIP; // the elbow, seen from the hand
      const art = hands.dyed(tone);
      c.save();
      // Their arm comes over the far edge of the counter, yours stops at the near one: the words are below it.
      c.beginPath(); if (dir > 0) c.rect(-20, yC - 3, W + 40, H); else c.rect(-20, 0, W + 40, yF); c.clip();
      c.translate(x, y); c.scale(k * dir * GRIP, k * GRIP);
      c.fillStyle = 'rgba(18,17,16,.2)'; c.beginPath(); c.ellipse(34, 13, 38, 11, 0, 0, 7); c.fill();
      const piece = (im, name, pad, lift) => {
        const q = HAND[name], w = q[2] + 2 * pad, h = q[3] + 2 * pad;
        c.save();
        // The drawing hangs down: here it lies on its side, thumb towards us.
        c.transform(0, -0.4, -0.4, 0, 59, -3);
        c.translate(q[6], q[7]); c.rotate(-lift * 0.034); c.scale(1, 1 - lift * 0.014);
        c.drawImage(im, q[0] - pad, q[1] - pad, w, h, -q[4] - pad, -q[5] - pad, w, h);
        c.restore();
      };
      for (const [im, pad] of [[hands.ink, 8], [art, 0]]) {
        piece(im, 'palm', pad, 0);
        for (let i = 0; i < 4; i++) piece(im, `f${i}`, pad, lifts[3 - i]);
      }
      // The sleeve: wider at the elbow, two folds, and the cuff.
      const ax = -sx - 58, ay = sy + 4, len = Math.hypot(ax, ay) || 1;
      c.translate(58, -4); c.rotate(Math.atan2(ay, ax));
      c.lineJoin = c.lineCap = 'round'; c.strokeStyle = INK; c.lineWidth = 3.4;
      c.fillStyle = cloth; c.beginPath(); c.moveTo(7, -14); c.quadraticCurveTo(len * 0.4, -17, len, -19); c.lineTo(len, 19); c.quadraticCurveTo(len * 0.45, 18, 7, 14); c.closePath(); c.fill(); c.stroke();
      c.fillStyle = band; c.beginPath(); c.moveTo(-1, -14.5); c.quadraticCurveTo(-3.5, 0, -1, 14.5); c.lineTo(8, 15.5); c.quadraticCurveTo(5.5, 0, 8, -15.5); c.closePath(); c.fill(); c.stroke();
      c.lineWidth = 2; c.beginPath(); c.moveTo(21, 13); c.quadraticCurveTo(26, 6, 24, -1); c.moveTo(36, -15); c.quadraticCurveTo(41, -9, 39, -3); c.stroke();
      c.restore();
    }

    function heap(x, y, from, to) {
      for (let i = from; i < to; i++) {
        const b = bills[i], fall = !still && s.hold && i === to - 1 ? (1 - Math.min(1, bill / 0.09)) * 16 : 0;
        c.save(); c.translate(x + b.x * k, y + (b.y - (i - from) * 1.15 - fall) * k); c.rotate(b.a * 0.6); c.scale(k, k * 0.62);
        c.fillStyle = i % 3 ? '#a9b58c' : '#bcc6a0'; c.strokeStyle = INK; c.lineWidth = 2;
        c.fillRect(-31, -17, 62, 34); c.strokeRect(-31, -17, 62, 34);
        c.strokeStyle = 'rgba(18,17,16,.5)'; c.lineWidth = 1.5; c.strokeRect(-26, -12, 52, 24);
        c.beginPath(); c.arc(0, 0, 8, 0, 7); c.stroke();
        c.restore();
      }
    }

    function person() {
      const x = cx + 84 * k, h = yC - y0;
      c.save(); c.beginPath(); c.rect(-20, 0, W + 40, yC - 3); c.clip();
      const breath = still ? 0 : Math.sin(clock * 2.4) * 0.8 * k;
      // They nod on their own words.
      const word = still || nod > 0.5 ? 0 : Math.sin((nod / 0.5) * Math.PI * 3) * (1 - nod / 0.5), ph = Math.min(h * 0.98, 230 * k);
      if (face) {
        const pw = (ph * face.width) / face.height;
        c.translate(x - lean * 9 * k, yC + 5 * k + breath + lean * 3 * k + Math.abs(word) * 2.4 * k); c.rotate(-0.06 * lean - 0.016 * word);
        c.drawImage(face, -pw / 2, -ph, pw, ph);
      } else if (gone) bust(c, x - lean * 9 * k, yC - ph * 0.7 + breath, ph / 38, people.them, { dir: -1, plain: true, deep: 40 }); // no picture: somebody, all the same
      c.restore();
    }

    function draw() {
      if (!W || !wall) return;
      c.save();
      if (shake > 0 && !still) c.translate(Math.sin(shake * 60) * 6 * shake, Math.cos(shake * 47) * 4 * shake);
      c.drawImage(wall, 0, 0, W, H);
      person();
      const y = yC + (yF - yC) * 0.42, end = s.outcome, d = still ? (dealt ? 1 : 0) : 1 - (1 - Math.min(1, dealt / 0.45)) ** 3;
      const n = Math.min(BILLS, Math.ceil(s.pile / 2.6)), sharp = end === 'won' && -s.gap <= 13;
      // A refused pile is shoved back across the counter.
      const shoved = back < 0.5 && !still ? Math.sin((back / 0.5) * Math.PI) * 24 : 0;
      const px = cx + (PILE - shoved) * k, elbow = [cx + 142 * k, yC - 30 * k], mine = [cx - 210 * k, Math.max(H + 30, yF + 90 * k)];
      const tip = HOME - hand * (HOME - PILE - 24);
      const drum = still || end ? 0 : 1 - hand;
      const lifts = [0, 1, 2, 3].map((i) => Math.max(0, Math.sin(beat - i * 0.8)) * 9 * drum);
      // My hand lays the bills, one flick for each.
      const flick = s.hold && !still ? Math.abs(Math.sin(bill * 34)) * 7 : 0;
      const my = [PILE - 26 - (s.hold ? 0 : 30), y + 20 * k - flick * k];
      if (sharp) {
        heap(px + d * 60 * k, y - d * 16 * k, 0, n);
        const up = still ? 0 : Math.sin(Math.min(dealt, 0.9) * 21) * 4 * k * d, m = cx - 4 * k;
        palm(m + (tip * k + cx - m - 26 * k) * (1 - d) - 26 * k * d, y + 20 * k + up, 1, elbow, [0, 0, 0, 0], sleeve, skin);
        palm(m + (cx + my[0] * k - m) * (1 - d) + 20 * k * d, y + 24 * k + up, -1, mine, [0, 0, 0, 0], rgb(you.sleeve), rgb(you.skin), RED);
      } else if (end === 'won' || end === 'lost') {
        // They sweep it in: all of it, or the half that pays for their time.
        const keep = end === 'lost' ? n >> 1 : 0;
        heap(px, y, 0, keep);
        heap(px + d * 150 * k, y - (end === 'lost' ? 6 * k : 0), keep, n);
        palm(cx + (PILE + 16 + d * 150) * k, y + 4 * k, 1, elbow, [0, 0, 0, 0], sleeve, skin);
      } else {
        const gone = end === 'backed' ? d * 190 * k : 0;
        heap(px - gone, y, 0, n);
        palm(cx + tip * k, y + 4 * k, 1, elbow, lifts, sleeve, skin);
        if (s.begun) palm(cx + my[0] * k - gone, my[1], -1, mine, [0, 0, 0, 0], rgb(you.sleeve), rgb(you.skin), RED);
      }
      if (n && !end) amount(y);
      c.restore();
    }

    // What is on the counter, in figures: red once it is more than they asked.
    function amount(y) {
      const text = money(worth(laid(s))), z = Math.round(Math.max(30, Math.min(54, 36 * k)));
      c.font = `italic 900 ${z}px "Playfair Display",Georgia,serif`;
      c.textAlign = 'center'; c.textBaseline = 'alphabetic'; c.lineJoin = 'round';
      const x = cx + 46 * k, b = Math.min(yF - 8, y + 34 * k + z * 0.9);
      c.strokeStyle = '#e4d8b9'; c.lineWidth = 9; c.strokeText(text, x, b);
      c.fillStyle = s.pile > 100 ? RED : INK; c.fillText(text, x, b);
    }

    function hud() {
      ash.style.transform = `translateX(${(clamp(s.patience, 0, 1) - 1) * 100}%)`;
      cig.classList.toggle('short', s.patience < 0.36);
      go.classList.toggle('on', s.hold);
      put(go.firstElementChild, s.hold ? w.on : w.go);
      put(go.lastElementChild, `${w.pocket} ${money(cash - worth(laid(s)))}`);
    }

    // ── Play ──
    function begin() {
      if (over || s.hold) return;
      const fresh = !s.begun;
      press(s);
      if (fresh && opts.first) say(w.watch);
      hud();
    }

    function after(what) {
      if (what === 'short') say(w.short);
      if (what === 'low') {
        const g = s.gap > 20 ? 0 : s.gap > 7 ? 1 : 2, last = s.offers === OFFERS - 1 || s.patience < 0.36;
        speak(w.no[g]);
        say(`${w.low[g]} ${last ? w.last : w.more}`, 'bad');
        back = 0; shake = 1;
        cue(last ? 'threat' : 'miss');
      }
      if (s.outcome) end();
      hud();
    }

    function end() {
      if (over) return;
      over = true;
      drop(s);
      const o = s.outcome, res = result(s), paid = money(worth(res.paid)), broke = laid(s) >= s.cap && s.offers;
      if (o !== 'backed') shake = 1;
      const e = document.createElement('div');
      e.className = `pl-haggle-end ${o}`;
      e.setAttribute('role', 'status');
      e.innerHTML = '<b></b><span></span>';
      e.firstChild.textContent = w[o];
      e.lastChild.textContent = o === 'lost' ? w.half(money(Math.floor(price / 2))) : o === 'backed' ? (broke ? w.broke : w.kept)
        : s.gap ? w.paid(paid, money(worth(s.figure))) : w.sharp(paid);
      e.style.top = `${y0 + (yC - y0) * 0.5}px`;
      root.append(e);
      talk.hidden = true;
      say('');
      low.style.visibility = 'hidden';
      cue(o);
      ending = clock + 2.3;
    }

    function letGo() {
      if (s.hold) after(offer(s));
    }
    function lose() {
      if (!s.hold) return;
      drop(s);
      hud();
    }

    function frame(now) {
      raf = requestAnimationFrame(frame);
      const dt = last ? Math.min(0.05, (now - last) / 1000) : 0;
      last = now;
      if (document.hidden || !dt) return;
      clock += dt;
      if (over) {
        dealt += dt;
        if (clock >= ending) return finish(result(s));
      } else if (s.begun) {
        const what = step(s, dt), n = Math.ceil(s.pile / 2.6);
        if (s.hold && s.wait <= 0) {
          bill += dt;
          if (n !== count) { bill = 0; count = n; if (n % 2) cue('tap'); }
          speak(w.mouth[mouth(s)]);
        }
        if (what || s.outcome) after(what);
        else hud();
      }
      back += dt;
      nod += dt;
      shake = Math.max(0, shake - dt * 3.2);
      // Their hand jumps home at a no, then comes back to where it wants to be.
      const to = back < 0.4 ? 0 : reach(s), near = clamp(1 - (s.figure - s.pile) / (s.far * 2), 0, 1);
      hand += clamp(to - hand, -dt * 5, dt * 5);
      lean += clamp((s.begun ? mouth(s) / 2 : 0) - lean, -dt * 4, dt * 4);
      beat += dt * (5 + near * 17);
      draw();
    }

    const on = [];
    const listen = (t, ev, fn) => { t.addEventListener(ev, fn); on.push(() => t.removeEventListener(ev, fn)); };
    let finger = null, leaving = false;
    listen(root, 'pointerdown', (e) => {
      if (e.button > 0 || finger !== null) return;
      leaving = !!e.target.closest('.pl-haggle-walk');
      if (leaving) return;
      e.preventDefault();
      if (over) { if (dealt > 0.7) finish(result(s)); return; }
      finger = e.pointerId;
      try { root.setPointerCapture(finger); } catch { /* the window listens too */ }
      begin();
    });
    listen(window, 'pointerup', (e) => { if (e.pointerId === finger) { finger = null; letGo(); } });
    listen(window, 'pointercancel', (e) => { if (e.pointerId === finger) { finger = null; lose(); } });
    // A mouse let go where nobody could see it.
    listen(window, 'pointermove', (e) => { if (e.pointerId === finger && e.pointerType === 'mouse' && !e.buttons) { finger = null; lose(); } });
    listen(root, 'contextmenu', (e) => e.preventDefault());
    // Only a press that began on it walks: not the finger that just let go of the bills.
    listen(walkAway, 'click', (e) => { if (over || !(leaving || !e.detail)) return; if (!s.begun) return finish(null); walk(s); end(); });
    // Screen readers press without a pointer: one press starts, the next one offers.
    listen(go, 'click', (e) => { if (e.detail || over) return; if (s.hold) letGo(); else begin(); });
    const KEYS = [' ', 'Enter', 'ArrowUp', 'ArrowRight'];
    const mineKey = (e) => KEYS.includes(e.key) && !(document.activeElement === walkAway && KEYS.indexOf(e.key) < 2);
    listen(window, 'keydown', (e) => {
      if (!mineKey(e)) return;
      e.preventDefault();
      if (e.repeat) return;
      if (over) { if (dealt > 0.7) finish(result(s)); } else if (finger === null) begin();
    });
    listen(window, 'keyup', (e) => { if (mineKey(e)) { e.preventDefault(); if (finger === null) letGo(); } });
    listen(window, 'blur', () => { finger = null; lose(); });
    listen(document, 'visibilitychange', () => { last = 0; if (document.hidden) { finger = null; lose(); } });
    const ro = new ResizeObserver(size);

    function finish(res) {
      if (live !== me) return;
      live = null;
      cancelAnimationFrame(raf); ro.disconnect(); on.forEach((f) => f()); root.remove();
      resolve(res);
    }
    const me = (live = { state: s, leave() { if (s.begun) walk(s); finish(s.begun ? result(s) : null); } });

    say(opts.first ? w.how : w.start);
    speak(w.hello);
    hud();
    host.append(root);
    ro.observe(root); ro.observe(top); ro.observe(low);
    size();
    document.fonts?.load('italic 900 36px "Playfair Display"').then(() => { if (live === me) draw(); }, () => {});
    raf = requestAnimationFrame(frame);
  });
}
