// Talk a corner over: hold and you talk, let go and you listen. Your voice climbs or sinks; keep it in the
// light of their eyes and the two hands come closer. When they speak, or a patrol car rolls by, hush.
// Contract: play(host, opts) -> { outcome: 'won' | 'backed' | 'lost', edge: 0..3 } | null.

import { P, cast, figure, mix, ready, spots, walk } from './puppet.js';

// ── The rules, without any drawing: also played by the test's simulated players ──

const clamp = (x, a, b) => Math.max(a, Math.min(b, x));
const RISE = 1.02; // how fast a voice climbs or sinks, in heights per second
const TELL = 0.5; // their body moves this long before their eyes do
const LOW = 0.08; // where they look while nobody should talk
const LEVELS = {
  easy: { talks: 2, car: 0, warn: 0.85, glide: 0.62, calm: 2.3, ease: -0.17 },
  medium: { talks: 2, car: 1, warn: 0.75, glide: 0.75, calm: 2, ease: 0.03 },
  hard: { talks: 3, car: 1, warn: 0.65, glide: 0.9, calm: 1.75, ease: 0.07 },
};
/** What they want to hear: less, the same, more. */
export const MOODS = { soft: 0.36, calm: 0.54, more: 0.74 };
/** The crew who can put in one good word. */
export const TALKERS = ['Smart', 'Loyal'];

function rngOf(seed) {
  let a = (seed >>> 0) || 1;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function create({ seed = 1, odds = 50, level = 'medium', first = false } = {}) {
  const r = rngOf(seed), lv = LEVELS[level] || LEVELS.medium, o = clamp((Number(odds) || 0) / 100, 0.05, 0.95), e = o + Math.max(0, o - 0.5) * 0.35 + lv.ease;
  const kinds = [...Array(lv.talks).fill('talk'), ...Array(lv.car).fill('car')];
  for (let i = kinds.length - 1; i > 0; i--) { const j = Math.floor(r() * (i + 1)); [kinds[i], kinds[j]] = [kinds[j], kinds[i]]; }
  const time = first ? 19 : 17, from = first ? 4.4 : 2.6, gap = (time - 2.2 - from) / kinds.length;
  return {
    r, lv, time, t: 0, v: 0.3, vel: 0, talking: false,
    p: (e - 0.5) * 0.2, // the hands: 1 they shake, -1 too far apart
    c: MOODS.calm, half: 0.15 + e * 0.052 + (first ? 0.015 : 0), give: 0.162 + e * 0.035, mood: 'calm', next: null, turn: lv.calm + (first ? 1.6 : 0.4),
    events: kinds.map((kind, i) => ({ kind, at: from + gap * (i + r() * 0.5) })), event: null,
    help: 0, helped: false, good: 0, cuts: 0, hit: false, over: false, outcome: null,
  };
}

/** What their eyes cover now, from and to, on the height of the voice (0..1). */
export function zone(s) {
  const h = s.half * (1 - 0.08 * Math.max(0, s.p)) * (s.help > 0 ? 1.4 : 1);
  return [s.c - h, s.c + h];
}
export const inside = (s) => { const [a, b] = zone(s); return s.v >= a && s.v <= b; };
/** Somebody else has the floor: they are speaking, or the Law is listening. */
export const hush = (s) => !!s.event && s.event.warn <= 0;

/** One good word from the crew: for a moment they listen to anything. */
export function word(s) {
  if (s.helped || s.over) return false;
  s.helped = true;
  s.help = 1.8;
  return true;
}

export function step(s, dt, hold) {
  if (s.over) return;
  s.t += dt;
  s.hit = false;
  s.talking = !!hold;
  s.vel += ((hold ? RISE : -RISE) - s.vel) * Math.min(1, dt / 0.11);
  s.v += s.vel * dt;
  if (s.v < 0 || s.v > 1) { s.v = clamp(s.v, 0, 1); s.vel = 0; }
  s.help = Math.max(0, s.help - dt);

  const ev = s.event;
  if (!ev && s.events.length && s.t >= s.events[0].at) {
    const { kind } = s.events.shift();
    s.event = { kind, warn: s.lv.warn, left: kind === 'car' ? 1.5 : 1.3 + s.r() * 0.5, age: 0, cut: false };
  } else if (ev?.warn > 0) ev.warn -= dt;
  else if (ev) {
    ev.age += dt;
    ev.left -= dt;
    // Talking over them, or under the nose of the Law.
    if (hold && ev.age > 0.3 && !ev.cut) { ev.cut = s.hit = true; s.cuts++; s.p -= ev.kind === 'car' ? 0.21 : 0.16; }
    if (ev.left <= 0) { s.event = null; s.turn = Math.max(s.turn, 1); }
  }
  // Their mood turns now and then, faster towards the end; never while somebody else has the floor.
  if (!s.event && s.help <= 0) {
    s.turn -= dt * (1 + 0.35 * (s.t / s.time));
    if (!s.next && s.turn <= TELL) {
      const all = Object.keys(MOODS).filter((m) => m !== s.mood);
      s.next = all[Math.floor(s.r() * all.length)];
    }
    if (s.next && s.turn <= 0) { s.mood = s.next; s.next = null; s.turn = s.lv.calm * (0.75 + s.r() * 0.6); }
  }
  const quiet = hush(s), to = quiet ? LOW : MOODS[s.mood], go = (quiet ? 3 : s.lv.glide) * dt;
  s.c += clamp(to - s.c, -go, go);

  if (inside(s) && !(quiet && hold)) {
    s.good += dt;
    s.p += s.give * (1 + 0.23 * Math.max(0, s.p)) * dt; // close to a deal, it goes faster
  } else {
    const [a, b] = zone(s), off = Math.max(a - s.v, s.v - b, 0);
    // Slow at first: the street forgives an awkward hello.
    s.p -= (0.476 + 0.24 * off) * Math.min(1, s.t / 5) * (1 + 0.42 * Math.min(0, s.p)) * dt;
  }
  if (s.p >= 1) s.outcome = 'won';
  else if (s.p <= -1) s.outcome = 'lost';
  else if (s.t >= s.time) s.outcome = s.p > 0 ? 'won' : 'backed';
  if (s.outcome) { s.over = true; s.p = clamp(s.p, -1, 1); }
}

/** How smooth it was, once it is won: a real handshake, a voice that stayed in the light, nobody cut off. */
export function edge(s) {
  if (s.outcome !== 'won') return 0;
  const share = s.good / s.t;
  return clamp((s.p >= 1) + (share > 0.7) + (share > 0.82) - s.cuts, 0, 3);
}

// ── Words ──

const T = {
  en: {
    how: 'Hold to talk, let go to listen. Keep your voice in the light of their eyes.',
    idle: 'Hold to talk', on: 'Let go to listen', hush: 'Shh! Let go', back: 'Hold to go on', open: 'Nobody\'s corner', mine: 'Yours now',
    aid: 'A good word', aidHint: 'puts in one good word: they listen to anything for a moment', law: 'The Law!', wait: 'Hold on…', cut: 'I was talking!', shut: 'Shut up! The Law!',
    won: 'Deal', backed: 'Another night', lost: 'No deal',
    wonSub: 'Shook on it. The corner is yours.', backedSub: 'Nobody said yes. Nobody said no.', lostSub: 'They are done listening.',
    say: ['Quiet nights. That\'s what I sell.', 'Nobody gets hurt. Nobody goes broke.', 'My mother shops here, you know.', 'You keep the chair. I keep the street.', 'Fifty-fifty. Fine. Sixty-forty.',
      'I brought coffee.', 'Same corner, better manners.', 'Call it a friendship. With rent.', 'I never lie on a Tuesday.', 'Your cousin likes me.', 'We even sweep the sidewalk.', 'One handshake. No paper.', 'Long day? I can fix long days.'],
    loud: ['I AM CALM!', 'JUST LISTEN!', 'IT\'S A GREAT DEAL!', 'WHO\'S SHOUTING?', 'TRUST ME!'],
    low: ['Uh… so…', 'Never mind…', 'It\'s, uh… you know…', 'I had a line for this…', 'Mmmh… right…'],
    them: ['My last partner said that too.', 'And who pays for the window?', 'My turn. Sit down.', 'You talk like a priest.', 'And on Sundays?', 'My knees say no. Go on.', 'What does your mother think?', 'Let me tell you about \'74.', 'Did you eat garlic, or what?'],
    Smart: 'Do the math. You win.', Loyal: 'Never broke a promise. I was there.',
    place: { stoop: 'These steps have seen worse.', kim: 'Who stacks your oranges? Beautiful.', shelter: 'The 9 is late. I never am.', goldstar: 'That watch in the window? Mine.', rialto: 'I cried at the second feature.',
      cabstand: 'Stop the meter, we\'re talking.', dock9: 'Crates fall. I catch them.', barber: 'Just a trim. Off the profits.', overpass: 'Nice ceiling. Loud neighbors.' },
  },
  fr: {
    how: 'Appuie pour parler, lâche pour écouter. Garde ta voix dans la lumière de son regard.',
    idle: 'Appuie pour parler', on: 'Lâche pour écouter', hush: 'Chut\u00a0! Lâche', back: 'Appuie pour reprendre', open: 'Un coin sans maître', mine: 'À toi, maintenant',
    aid: 'Un mot pour toi', aidHint: 'glisse un mot pour toi\u00a0: pendant un moment, tout passe', law: 'Les flics\u00a0!', wait: 'Attends…', cut: 'Je parlais\u00a0!', shut: 'Tais-toi\u00a0! Les flics\u00a0!',
    won: 'Marché conclu', backed: 'Une autre fois', lost: 'Pas d\'accord',
    wonSub: 'Une poignée de main. Le coin est à\u00a0toi.', backedSub: 'Ni oui, ni non. On en reste là.', lostSub: 'Plus personne ne t\'écoute.',
    say: ['Des nuits calmes. Je vends que ça.', 'Zéro blessé, zéro fauché.', 'Ma mère fait ses courses ici, tu sais.', 'Tu gardes ta chaise, je garde la rue.', 'Moitié-moitié. Bon, soixante-quarante.',
      'J\'ai apporté le café.', 'Le même coin, avec des manières.', 'Vois ça comme une amitié. Avec un loyer.', 'Je mens jamais le mardi.', 'Ta cousine m\'aime bien.', 'On balaie même le trottoir.', 'Une poignée de main, pas de papier.', 'Dure journée\u00a0? Ça se soigne.'],
    loud: ['JE SUIS CALME\u00a0!', 'MAIS ÉCOUTE-MOI\u00a0!', 'C\'EST UNE AFFAIRE\u00a0!', 'QUI CRIE\u00a0? MOI\u00a0?', 'FAIS-MOI CONFIANCE\u00a0!'],
    low: ['Euh… donc…', 'Non, rien…', 'Enfin… tu vois…', 'J\'avais préparé un truc…', 'Mmmh… bref…'],
    them: ['Mon dernier associé disait pareil.', 'Et la vitrine, qui la paie\u00a0?', 'À moi. Assieds-toi.', 'Tu parles comme un curé.', 'Et le dimanche\u00a0?', 'Mes genoux disent non. Continue.', 'Et ta mère, elle en pense quoi\u00a0?', 'Laisse-moi te raconter 74.', 'T\'as mangé de l\'ail, ou quoi\u00a0?'],
    Smart: 'Fais le calcul\u00a0: t\'y gagnes.', Loyal: 'Une promesse, ici, ça tient. J\'y étais.',
    place: { stoop: 'Ces marches ont vu pire.', kim: 'Tes oranges\u00a0? Un chef-d\'œuvre.', shelter: 'Le 9 est en retard. Moi, jamais.', goldstar: 'La montre en vitrine\u00a0? C\'est la mienne.', rialto: 'J\'ai pleuré au deuxième film.',
      cabstand: 'Coupe le compteur, on cause.', dock9: 'Les caisses tombent. Je rattrape.', barber: 'Juste une petite coupe. Dans la recette.', overpass: 'Joli plafond. Voisins bruyants.' },
  },
};

// ── The screen ──

const CSS = `
.pl-talk{position:absolute;inset:0;overflow:hidden;background:var(--ink,#121110);color:var(--paper,#f6f1e3);font:400 16px/1.3 var(--body,Georgia,serif);touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;cursor:pointer}
.pl-talk *{box-sizing:border-box}
.pl-talk canvas{position:absolute;inset:0;width:100%;height:100%;display:block}
.pl-talk-top{position:absolute;left:0;top:env(safe-area-inset-top,0px);width:100%;max-width:660px;padding:8px 134px 0 10px;pointer-events:none}
.pl-talk-sign{min-height:52px;display:flex;align-items:center;gap:10px;padding:5px 12px 5px 6px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-bottom:5px solid var(--gang)}
.pl-talk-sign img{width:44px;height:44px;flex:none;object-fit:cover;object-position:50% 12%}
.pl-talk-sign div{min-width:0}
.pl-talk-sign b{display:block;font:italic 900 19px/1.05 var(--display,Georgia,serif);overflow-wrap:anywhere}
.pl-talk-sign span{display:block;margin-top:2px;font:700 14px/1.15 var(--label,sans-serif)}
.pl-talk-low{position:absolute;left:50%;bottom:calc(10px + env(safe-area-inset-bottom,0px));transform:translateX(-50%);width:min(600px,calc(100% - 20px));display:grid;gap:8px}
.pl-talk-how{margin:0;min-height:42px;display:grid;place-items:center;text-align:center;text-wrap:balance}
.pl-talk-row{display:flex;gap:8px}
.pl-talk .pl-talk-low button{margin:0;min-height:60px;border:0;border-radius:0;box-shadow:none;letter-spacing:0;text-transform:none;cursor:pointer;touch-action:none;transform:none;transition:none;color:var(--ink,#121110)}
.pl-talk .pl-talk-low .pl-talk-go,.pl-talk .pl-talk-low .pl-talk-go:hover{flex:1;min-width:0;padding:0 10px;font:900 19px/1.1 var(--label,sans-serif);background:var(--paper,#f6f1e3);border-bottom:6px solid #a89f8a}
.pl-talk .pl-talk-low .pl-talk-go.on,.pl-talk .pl-talk-low .pl-talk-go.on:hover{background:var(--red,#c8201a);color:var(--paper,#f6f1e3);border-bottom-width:2px;border-color:#7d120e}
.pl-talk .pl-talk-low .pl-talk-go.hush,.pl-talk .pl-talk-low .pl-talk-go.hush:hover{background:#ffd98a;color:var(--ink,#121110);border-color:var(--red,#c8201a)}
.pl-talk .pl-talk-low .pl-talk-aid,.pl-talk .pl-talk-low .pl-talk-aid:hover{flex:none;max-width:46%;padding:0 10px 0 0;display:flex;align-items:center;gap:8px;overflow:hidden;text-align:left;font:700 14px/1.15 var(--label,sans-serif);background:var(--ink-2,#3d3a35);color:var(--paper,#f6f1e3)}
.pl-talk .pl-talk-low .pl-talk-aid.in,.pl-talk .pl-talk-low .pl-talk-aid.in:hover{background:#ffd98a;color:var(--ink,#121110)}
.pl-talk .pl-talk-low .pl-talk-aid[aria-disabled=true]:not(.in){opacity:.4;cursor:default}
.pl-talk-aid i{align-self:stretch;width:42px;flex:none;background:#cdbf9c 50% 12%/205% no-repeat}
.pl-talk-aid span:first-child{padding-left:10px}
.pl-talk-aid b{display:block;font:900 16px/1.1 var(--label,sans-serif)}
.pl-talk button:focus-visible{outline:3px solid #ffd98a;outline-offset:2px}
.pl-talk-end{position:absolute;left:50%;top:var(--at,30%);width:min(86%,400px);transform:translate(-50%,-50%) rotate(-3deg);padding:12px 16px 14px;text-align:center;text-wrap:balance;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:3px solid var(--ink,#121110);box-shadow:8px 8px 0 var(--ink,#121110)}
.pl-talk:not(.still) .pl-talk-end{animation:pl-talk-slam .28s cubic-bezier(.2,1.4,.4,1) both}
.pl-talk-end.won{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-talk-end b{display:block;font:italic 900 34px/1 var(--display,Georgia,serif)}
.pl-talk-end span{display:block;margin-top:6px;font-size:17px}
@keyframes pl-talk-slam{from{opacity:0;transform:translate(-50%,-50%) rotate(-9deg) scale(1.8)}}
@media (min-width:900px){.pl-talk-top{left:50%;transform:translateX(-50%)}}
@media (max-height:480px){.pl-talk-top{max-width:440px;padding:6px 0 0 8px}.pl-talk-sign{min-height:44px;padding:3px 10px 3px 5px}.pl-talk-sign img{width:36px;height:36px}.pl-talk-low{gap:4px;bottom:calc(6px + env(safe-area-inset-bottom,0px))}.pl-talk-how{min-height:22px;font-size:15px}.pl-talk .pl-talk-low button{min-height:50px}.pl-talk-end{padding:6px 14px 8px}.pl-talk-end b{font-size:26px}.pl-talk-end span{margin-top:2px;font-size:15px}}
`;

const GOLD = '#ffd98a';
const WIDE = 170, NEAR = 84; // between the two, when it is lost and when they shake hands
const COLUMN = 34; // half of the air between them that belongs to the voice
const Y = (v) => -72 - 86 * v;
const lerp = (a, b, k) => a + (b - a) * k;
const url = (dir, f, ext) => (/[/.]/.test(f) ? f : `/${dir}/${f}.${ext}`);

// The same joints as the standoff, the far hand held out. `k`: how close they are to shaking on it.
// nx, hx, hy: how the body leans. The last four: what the other arm says.
function stand(k, [nx, hx, hy, ex, ey, ax, ay]) {
  return [0, -47, nx, -79, hx, hy, ex, ey, ax, ay, nx + lerp(13, 27, k), lerp(-60, -70, k), lerp(27, 52, k), lerp(-56, -61, k), 6, -24, 9, 0, -5, -24, -9, 0, 0, 0, 0];
}
const BODY = {
  calm: [1, 4, -92, -9, -62, -5, -47], more: [7, 13, -90, -13, -70, -1, -95], soft: [-7, -8, -92, -4, -60, 14, -72],
  speak: [4, 8, -92, -4, -62, 10, -84], away: [-3, -3, -93, -11, -62, -7, -47], talk: [3, 7, -91, -5, -58, 9, -67], turned: [-7, -11, -92, -13, -62, -9, -47],
};

let live = null;
/** Closes the game: null before the first word, walking away after it. */
export function stop() { live?.finish(live.begun() ? { outcome: 'backed', edge: 0 } : null); }

export function play(host, opts = {}) {
  stop();
  return new Promise((resolve) => {
    if (!document.getElementById('pl-talk-css')) {
      const st = document.createElement('style');
      st.id = 'pl-talk-css';
      st.textContent = CSS;
      document.head.append(st);
    }
    const w = T[opts.lang === 'fr' ? 'fr' : 'en'], still = !!opts.still, s = create(opts);
    const cue = (n) => { try { opts.cue?.(n); } catch { /* sound is a bonus */ } };
    const gang = opts.holder?.color || '#6d6a63', helper = (opts.crew || []).find((m) => TALKERS.includes(m.trait));
    const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
    const root = el('div', `pl-talk${still ? ' still' : ''}`), cv = el('canvas'), top = el('div', 'pl-talk-top'), sign = el('div', 'pl-talk-sign'), low = el('div', 'pl-talk-low');
    const how = el('p', 'pl-talk-how', w.how), row = el('div', 'pl-talk-row'), go = el('button', 'pl-talk-go', w.idle), names = el('div'), who = el('span', '', [opts.who?.name, opts.holder?.name].filter(Boolean).join(' · ') || w.open);
    root.style.setProperty('--gang', gang);
    names.append(el('b', '', opts.name || opts.title || ''), who);
    sign.append(names);
    const pic = opts.who?.face ? url('cast', opts.who.face, 'webp') : opts.holder?.logo ? url('logos', opts.holder.logo, 'svg') : null;
    if (pic) { const im = el('img'); im.alt = ''; im.onerror = () => im.remove(); im.src = pic; sign.prepend(im); }
    top.append(sign);
    cv.setAttribute('role', 'img');
    cv.setAttribute('aria-label', w.how);
    how.setAttribute('role', 'status');
    go.type = 'button';
    let aid = null;
    if (helper) {
      const name = helper.name.split(' ')[0], tx = el('span');
      aid = el('button', 'pl-talk-aid');
      aid.type = 'button';
      aid.setAttribute('aria-label', `${name} ${w.aidHint}`);
      if (helper.face) { const f = el('i'); f.style.backgroundImage = `url("${url('cast', helper.face, 'webp')}")`; aid.append(f); }
      tx.append(el('b', '', name), w.aid);
      aid.append(tx);
      row.append(aid);
    }
    row.append(go);
    low.append(how, row);
    root.append(cv, top, low);
    host.append(root);

    const c = cv.getContext('2d'), css = getComputedStyle(root), of = (n, d) => css.getPropertyValue(n).trim() || d;
    const INK = of('--ink', '#121110'), PAPER = of('--paper', '#f6f1e3'), RED = of('--red', '#c8201a'), LABEL = of('--label', 'sans-serif');
    const people = cast(opts), mate = people.crew[(opts.crew || []).indexOf(helper)];
    let W = 0, H = 0, S = 1, floor = 0, roof = 0, street = null, raf = 0, last = 0, clock = 0, begun = false, paused = false, done = false, ended = 0, shake = 0, near = (s.p + 1) / 2;
    let mine = null, theirs = null, burst = null, bits = [], drop = 0, since = 9, timer = 0, bag = [], shown = '';
    const me = stand(near, BODY.calm), them = stand(near, BODY.calm);

    // ── The street, painted once ──

    function size() {
      const b = root.getBoundingClientRect();
      if (!b.width || !b.height) return;
      const d = Math.min(2, window.devicePixelRatio || 1);
      W = b.width; H = b.height;
      cv.width = Math.round(W * d); cv.height = Math.round(H * d);
      c.setTransform(d, 0, 0, d, 0, 0);
      roof = top.offsetTop + top.offsetHeight + 6;
      const deep = low.offsetTop - roof;
      S = clamp(Math.min(deep / 202, W / 228), 0.6, 2.8);
      // Tall screens keep the pair in the lower half, near the thumb.
      floor = low.offsetTop - Math.max(14 * S, (deep - 202 * S) * 0.3);
      street = document.createElement('canvas');
      street.width = cv.width; street.height = cv.height;
      const p = street.getContext('2d');
      p.scale(d, d);
      paint(p);
      draw();
    }
    function paint(p) {
      const r = rngOf(opts.seed ?? 1), mid = W / 2;
      p.fillStyle = '#1b1916'; p.fillRect(0, 0, W, H);
      // The lamplight behind them, in dots.
      p.fillStyle = '#4b4336';
      const cy = floor - 96 * S, R = 128 * S;
      for (let y = 0, n = 0; y < floor; y += 7, n++) for (let x = n % 2 ? 3.5 : 0; x < W + 7; x += 7) {
        const k = 1 - Math.hypot(x - mid, (y - cy) * 0.85) / R;
        if (k > 0) { p.beginPath(); p.arc(x, y, Math.min(4.2, 1 + k * 5), 0, 7); p.fill(); }
      }
      // The houses over the road: a few people are still up.
      for (let x = -r() * 40 * S; x < W;) {
        const bw = (52 + r() * 34) * S, bh = Math.max(118 + r() * 62, (0.5 + r() * 0.32) * (floor / S)) * S, y0 = floor - 18 * S - bh;
        if (Math.abs(x + bw / 2 - mid) > 62 * S) {
          p.fillStyle = '#121110'; p.fillRect(x, y0, bw - 3, bh); p.fillRect(x - 3, y0 - 5, bw + 3, 7);
          for (let wy = y0 + 14 * S; wy < floor - 52 * S; wy += 27 * S) for (let wx = x + 9 * S; wx < x + bw - 16 * S; wx += 18 * S) {
            p.fillStyle = r() < 0.24 ? '#a98f55' : '#26231f'; p.fillRect(wx, wy, 9 * S, 15 * S);
            p.fillStyle = '#121110'; p.fillRect(wx, wy + 7 * S, 9 * S, 1.6 * S);
          }
        }
        x += bw;
      }
      // The street lamp on its wire.
      const ly = floor - 190 * S;
      if (ly > roof + 30) {
        p.strokeStyle = p.fillStyle = '#8a7f66'; p.lineWidth = 2; p.beginPath(); p.moveTo(mid, 0); p.lineTo(mid, ly); p.stroke();
        p.beginPath(); p.moveTo(mid - 5 * S, ly); p.lineTo(mid + 5 * S, ly); p.lineTo(mid + 17 * S, ly + 10 * S); p.lineTo(mid - 17 * S, ly + 10 * S); p.fill();
        p.fillStyle = GOLD; p.beginPath(); p.arc(mid, ly + 10.5 * S, 6 * S, 0, Math.PI); p.fill();
      }
      p.fillStyle = '#0d0c0b'; p.fillRect(0, floor - 18 * S, W, 14 * S);
      p.fillStyle = '#3a352d'; p.fillRect(0, floor - 5 * S, W, H);
      p.fillStyle = PAPER; p.globalAlpha = 0.35; p.fillRect(0, floor - 5 * S, W, 2); p.globalAlpha = 1;
      // The lamp's circle on the pavement: whoever steps out of it is gone.
      p.fillStyle = '#cdbf9c'; p.beginPath(); p.ellipse(mid, floor + 2 * S, 106 * S, 9 * S, 0, 0, 7); p.fill();
      p.fillStyle = '#100f0e'; p.fillRect(0, floor + 13 * S, W, H);
    }

    // ── The picture ──

    const line = (width, col, ...pts) => { c.lineWidth = width; c.strokeStyle = col; c.beginPath(); for (let i = 0; i < pts.length; i += 2) c.lineTo(pts[i], pts[i + 1]); c.stroke(); };
    const friend = () => helper && W / S > 330; // room enough to bring them along
    const spread = () => lerp(WIDE, NEAR, near) / 2;

    function draw() {
      if (!street) return;
      c.save();
      if (shake > 0 && !still) c.translate(Math.sin(shake * 60) * 7 * shake, Math.cos(shake * 47) * 4 * shake);
      c.drawImage(street, 0, 0, W, H);
      c.translate(W / 2, floor);
      c.scale(S, S);
      c.lineCap = c.lineJoin = 'round';
      const X = spread(), car = s.event?.kind === 'car' ? s.event : null;
      if (car) patrol(car);
      if (!done) light(X);
      const bob = still ? 0 : Math.sin(clock * 3.6) * 0.01;
      const out = done && s.outcome !== 'won' ? Math.min(60, (clock - ended) * 34) : 0, turned = done && s.outcome === 'lost';
      const scared = hush(s) && car;
      const t = still ? 0 : clock * 1000, leaves = Math.min(1, out / 9), stride = out * 0.1;
      if (friend()) figure(c, -X - 46, -3, 0.86, 1, P.idle, { who: mate, t, coat: RED });
      hands(X);
      // Whoever has had enough turns round and walks.
      const theyGo = !still && turned && out > 3, youGo = !still && !turned && out > 3;
      figure(c, X + (theyGo ? out : 0), 0, 1, theyGo ? 1 : -1, theyGo ? mix(them, walk(stride), leaves) : them, { who: people.them, t, coat: gang, look: !theyGo && (scared || turned) ? -1 : 1, talk: s.event?.kind === 'talk' && !done && !scared }, 1 + bob);
      figure(c, -X - (youGo ? out : 0), 0, 1, youGo ? -1 : 1, youGo ? mix(me, walk(stride), leaves) : me, { who: people.you, t, coat: RED, look: !youGo && (scared || (done && s.outcome === 'backed')) ? -1 : 1, talk: s.talking && !done && !scared }, 1 - bob);
      if (!done) voice(X);
      for (const b of bits) { c.globalAlpha = Math.min(1, b.life * 3); c.fillStyle = b.good ? PAPER : '#ff7a6b'; c.beginPath(); c.arc(b.x, b.y, 1.9, 0, 7); c.fill(); }
      c.globalAlpha = 1;
      if (burst) star(burst);
      c.restore();
      if (!done) smoke();
      if (mine) bubble(mine, -1, X);
      if (theirs) bubble(theirs, 1, X);
    }

    // The two hands and what is left between them: a full line when it would be a deal, dots while it is not.
    function hands(X) {
      const [x1, y1] = spots(people.you, me).far, [x2, y2] = spots(people.them, them).far, a = X - Math.max(x1, x2), col = s.p > 0 ? GOLD : s.p < -0.55 ? '#ff7a6b' : PAPER;
      if (a < 5 || done) return;
      if (s.p <= 0) c.setLineDash([1, 7]);
      line(6, INK, x1 - X, y1, X - x2, y2); line(3, col, x1 - X, y1, X - x2, y2);
      c.setLineDash([]);
    }

    // Where they look. Keep the voice in it.
    function light(X) {
      const [a, b] = zone(s), [ex, py] = spots(people.them, them).eyes, px = X - ex - 1, y0 = Y(a), y1 = Y(b), inn = inside(s), far = Math.max(-COLUMN, -X + 18), k = (px - far) / px;
      const at = (y) => py + (y - py) * k;
      c.beginPath(); c.moveTo(px, py); c.lineTo(far, at(y1)); c.lineTo(far, at(y0)); c.closePath();
      const beam = c.createLinearGradient(px, 0, far, 0);
      beam.addColorStop(0, GOLD); beam.addColorStop(0.7, GOLD); beam.addColorStop(1, 'rgba(255,217,138,.15)');
      c.globalAlpha = inn || !begun ? 0.95 : 0.5; c.fillStyle = beam; c.fill(); c.globalAlpha = 1;
      for (const y of [y0, y1]) { line(5, INK, -8, y, 8, y); line(2.4, PAPER, -8, y, 8, y); }
      // On the hard ones, only their body says where they will look next.
      if (s.next && s.lv !== LEVELS.hard && !hush(s)) {
        const up = MOODS[s.next] > MOODS[s.mood], y = up ? y1 - 7 : y0 + 7, d = up ? -5 : 5;
        for (const [q, col] of [[5, INK], [2.4, GOLD]]) line(q, col, -6, y, 0, y + d, 6, y);
      }
    }

    // Your voice: a red word on a thread. Out of the light it goes dark and prickly.
    function voice(X) {
      const y = Y(s.v), inn = inside(s) && !(hush(s) && s.talking), [lx, my] = spots(people.you, me).mouth, mx = lx - X + 3, n = 14;
      const thread = (q, col) => {
        c.beginPath(); c.moveTo(mx, my);
        for (let i = 1; i <= n; i++) { const k = i / n, bend = Math.sin(k * Math.PI) * (s.talking && !still ? Math.sin(k * 15 - clock * 22) * 3 : 0); c.lineTo(lerp(mx, -8, k), lerp(my, y, k * k * (3 - 2 * k)) + bend); }
        c.lineWidth = q; c.strokeStyle = col; c.stroke();
      };
      if (!s.talking) c.setLineDash([2, 5]);
      thread(5, INK); thread(2.4, PAPER);
      c.setLineDash([]);
      const blob = (grow, col) => {
        c.beginPath();
        if (inn) c.ellipse(0, y, 11.5 + grow, 9.5 + grow, 0, 0, 7);
        else for (let i = 0; i < 18; i++) { const q = (i % 2 ? 9 : 13.5) + grow, t = (i / 18) * Math.PI * 2; c.lineTo(Math.cos(t) * q, y + Math.sin(t) * q * 0.86); }
        c.closePath(); c.fillStyle = col; c.fill();
      };
      blob(4, INK); blob(2, PAPER); blob(0, inn ? RED : '#3d3a35');
      for (const i of [-1, 0, 1]) { const h = s.talking ? (still ? 3.5 - Math.abs(i) : 1.6 + Math.abs(Math.sin(clock * 15 + i * 1.3)) * 3) : 0.2; line(2.2, PAPER, i * 4.4, y - h, i * 4.4, y + h); }
    }

    // A patrol car over the road, slow, with its window down.
    function patrol(ev) {
      const half = W / S / 2, k = ev.warn > 0 ? 0 : clamp(ev.age / (ev.age + ev.left), 0, 1), x = still ? (ev.warn > 0 ? half - 34 : 0) : ev.warn > 0 ? half + 62 - (1 - ev.warn / s.lv.warn) * 40 : lerp(half + 22, -half - 90, k), y = -14;
      c.fillStyle = 'rgba(255,236,170,.28)'; c.beginPath(); c.moveTo(x - 44, y - 13); c.lineTo(x - 200, y - 34); c.lineTo(x - 200, y + 6); c.fill();
      const shape = (g, col) => { c.fillStyle = c.strokeStyle = col; c.lineWidth = g; c.beginPath(); for (const [a, b] of [[-48, -6], [-48, -18], [-26, -21], [-16, -36], [18, -36], [30, -21], [48, -18], [48, -6]]) c.lineTo(x + a, y + b); c.closePath(); c.fill(); c.stroke(); };
      shape(7, INK); shape(3, PAPER);
      c.fillStyle = INK; c.fillRect(x - 47, y - 17, 94, 3); c.beginPath(); c.moveTo(x - 20, y - 22); c.lineTo(x - 13, y - 33); c.lineTo(x - 1, y - 33); c.lineTo(x - 1, y - 22); c.fill(); c.fillRect(x + 3, y - 33, 13, 11);
      for (const a of [-29, 29]) { c.fillStyle = INK; c.beginPath(); c.arc(x + a, y - 4, 9, 0, 7); c.fill(); c.fillStyle = '#8a7f66'; c.beginPath(); c.arc(x + a, y - 4, 4, 0, 7); c.fill(); }
      const on = still || Math.sin(clock * 9) > 0;
      c.fillStyle = INK; c.fillRect(x - 12, y - 45, 26, 9); c.fillStyle = on ? RED : '#5b1512'; c.fillRect(x - 10, y - 43, 10, 6); c.fillStyle = on ? '#4a4640' : PAPER; c.fillRect(x + 2, y - 43, 10, 6);
    }

    function star(b) {
      const k = still ? 1 : 0.6 + 0.4 * Math.min(1, b.t / 0.12);
      c.globalAlpha = clamp((0.55 - b.t) * 4, 0, 1);
      for (const [g, col] of [[4, INK], [0, b.good ? GOLD : RED]]) {
        c.fillStyle = col; c.beginPath();
        for (let i = 0; i < 22; i++) { const q = ((i % 2 ? 17 : 31 + ((i * 37) % 11)) + g) * k, t = (i / 22) * Math.PI * 2; c.lineTo(b.x + Math.cos(t) * q, b.y + Math.sin(t) * q); }
        c.fill();
      }
      c.globalAlpha = 1;
    }

    // The time you have: one cigarette, theirs.
    const beside = () => W / 2 - (COLUMN + 4) * S > 200; // room for the words beside the voice, not above it
    function smoke() {
      const full = Math.min(W - 40, 330), x0 = W / 2 - full / 2, y = roof + 12, left = 1 - s.t / s.time, x = x0 + 34 + (full - 34) * left, hot = left < 0.25 && !still ? 1 + Math.abs(Math.sin(clock * 8)) * 0.5 : 1;
      c.fillStyle = INK; c.fillRect(x0 - 3, y - 8, x - x0 + 9, 16);
      c.fillStyle = PAPER; c.fillRect(x0, y - 5, x - x0, 10);
      c.fillStyle = '#c98f4a'; c.fillRect(x0, y - 5, 30, 10);
      c.fillStyle = RED; c.beginPath(); c.ellipse(x + 1, y, 5 * hot, 5.6 * hot, 0, 0, 7); c.fill();
      c.fillStyle = GOLD; c.beginPath(); c.arc(x + 1, y, 2.2 * hot, 0, 7); c.fill();
      c.strokeStyle = 'rgba(246,241,227,.4)'; c.lineWidth = 2; c.beginPath();
      for (let i = 0; i <= 12; i++) c.lineTo(x + 8 + i * 2.4, y - 2 - i * 0.7 + Math.sin(i * 0.9 - (still ? 0 : clock * 3)) * i * 0.35);
      c.stroke();
    }

    // Scraps of talk over a head, always clear of the voice.
    function bubble(b, side, X) {
      const wide = beside(), head = W / 2 + side * (X - (side > 0 ? them : me)[4] + (b.gold && friend() ? 46 : 0)) * S;
      const max = wide ? Math.min(270, W / 2 - (COLUMN + 4) * S - 14) : Math.min(260, W * 0.68);
      c.font = `800 16px ${LABEL}`;
      const wrap = (room) => { const out = []; for (const word of b.text.split(' ')) { const t = out.length ? `${out.at(-1)} ${word}` : word; if (out.length && c.measureText(t).width <= room) out[out.length - 1] = t; else out.push(word); } return out; };
      let rows = wrap(max - 22);
      // Lines of about the same length, no word left alone.
      for (let room = max - 34; rows.length > 1 && room > 80; room -= 12) { const t = wrap(room); if (t.length > rows.length || t.some((x) => c.measureText(x).width > room)) break; rows = t; }
      const bw = Math.max(...rows.map((t) => c.measureText(t).width)) + 22, bh = rows.length * 19 + 13, tip = wide ? floor - 114 * S : floor - 166 * S, y = Math.max(roof + (wide ? 2 : 24), tip - 10 - bh);
      const x = wide ? (side < 0 ? clamp(head - bw * 0.6, 7, W / 2 - (COLUMN + 4) * S - bw) : clamp(head - bw * 0.4, W / 2 + (COLUMN + 4) * S, W - bw - 7)) : side < 0 ? 8 : W - bw - 8;
      c.save();
      if (b.life < 0.2) c.globalAlpha = Math.max(0, b.life * 5);
      if (!still && b.age < 0.12) { const k = 0.7 + 2.5 * b.age; c.translate(x + bw / 2, y + bh); c.scale(k, k); c.translate(-x - bw / 2, -y - bh); }
      const tx = clamp(head, x + 14, x + bw - 14), shape = () => { c.beginPath(); c.moveTo(x, y); c.lineTo(x + bw, y); c.lineTo(x + bw, y + bh); c.lineTo(tx + 8, y + bh); c.lineTo(tx + side * 3, y + bh + 11); c.lineTo(tx - 8, y + bh); c.lineTo(x, y + bh); c.closePath(); };
      shape(); c.lineWidth = 6; c.strokeStyle = INK; c.stroke();
      c.fillStyle = b.hot ? RED : b.gold ? GOLD : PAPER; c.fill();
      c.fillStyle = b.hot ? PAPER : INK; c.textBaseline = 'middle'; c.textAlign = 'left';
      rows.forEach((t, i) => c.fillText(t, x + 11, y + 16.5 + i * 19));
      c.restore();
    }

    // ── What is said ──

    const speak = (text, more) => ({ text, age: 0, life: 1.7, ...more });
    const place = w.place[opts.corner];
    function scrap() {
      if (!bag.length) { bag = w.say.map((t) => [Math.random(), t]).sort((a, b) => a[0] - b[0]).map((x) => x[1]); if (place) bag.push(place); }
      const [a, b] = zone(s), odd = s.v > b + 0.04 ? w.loud : s.v < a - 0.12 ? w.low : null;
      mine = speak(odd ? odd[Math.floor(Math.random() * odd.length)] : bag.pop());
      since = 0;
    }

    function label() {
      const quiet = !!s.event && !done, text = paused ? w.back : quiet ? w.hush : s.talking ? w.on : w.idle, cls = `pl-talk-go${quiet && !paused ? ' hush' : s.talking && !paused ? ' on' : ''}`;
      if (shown === text + cls) return;
      shown = text + cls;
      go.textContent = text;
      go.className = cls;
    }

    // ── Play ──

    function tick(dt) {
      const was = s.event, held = holds.size > 0;
      step(s, dt, held);
      const ev = s.event;
      if (ev && ev !== was) {
        theirs = speak(ev.kind === 'car' ? w.law : w.wait, { life: s.lv.warn + (ev.kind === 'car' ? 0.5 : 0.05), hot: ev.kind === 'car' });
        mine = null;
        ev.line = false;
        cue(ev.kind === 'car' ? 'threat' : 'page');
      } else if (ev?.kind === 'talk' && ev.warn <= 0 && !ev.line) {
        ev.line = true;
        theirs = speak(w.them[Math.floor(Math.random() * w.them.length)], { life: ev.left + 0.1 });
      }
      if (s.hit) {
        theirs = speak(ev?.kind === 'car' || was?.kind === 'car' ? w.shut : w.cut, { hot: true });
        mine = null;
        shake = 1;
        burst = { x: 0, y: Y(s.v), t: 0, good: false };
        cue('miss');
      }
      since += dt;
      if (held && !ev && !theirs && since > (s.v > zone(s)[1] ? 0.9 : 1.75)) scrap();
      // Good words fly to their ear, the others fall flat.
      drop += dt;
      if (held && !still && drop > 0.11) { drop = 0; const good = inside(s) && !ev; bits.push({ x: 12, y: Y(s.v), good, life: good ? 0.5 : 0.4, vx: good ? (spread() - 26) / 0.5 : 20 + Math.random() * 30, vy: good ? (them[5] - Y(s.v)) / 0.5 : -20 }); }
      if (s.over) end();
    }

    function end() {
      done = true;
      ended = clock;
      holds.clear();
      mine = theirs = null;
      bits = [];
      const card = el('div', `pl-talk-end ${s.outcome}`);
      card.setAttribute('role', 'status');
      card.append(el('b', '', w[s.outcome]), el('span', '', w[`${s.outcome}Sub`]));
      card.style.setProperty('--at', `${Math.max(roof + 34, floor - 158 * S)}px`);
      root.append(card);
      row.style.visibility = 'hidden';
      if (s.outcome === 'won') { root.style.setProperty('--gang', RED); who.textContent = w.mine; burst = { x: 0, y: -50, t: -0.25, good: true }; }
      cue(s.outcome === 'won' ? 'stamp' : s.outcome === 'lost' ? 'bad' : 'page');
      timer = setTimeout(leave, 1500);
    }
    const leave = () => finish({ outcome: s.outcome, edge: edge(s) });

    function pose(dt) {
      const k = still ? 1 : Math.min(1, dt * 11), aim = done && s.outcome === 'won' ? 1 : (s.p + 1) / 2, ev = s.event;
      near += (aim - near) * Math.min(1, dt * 9);
      const their = done ? (s.outcome === 'won' ? 'calm' : 'turned') : ev?.kind === 'talk' ? 'speak' : ev && ev.warn <= 0 ? 'away' : s.next || s.mood;
      const my = done ? (s.outcome === 'backed' ? 'away' : 'calm') : ev?.kind === 'car' && ev.warn <= 0 ? 'away' : s.talking ? 'talk' : 'calm';
      const turn = (body, name, wave) => { const to = stand(near, BODY[name]); if (wave && !still) { to[8] += Math.sin(clock * 11) * 4; to[9] += Math.cos(clock * 9) * 6; } for (let i = 0; i < to.length; i++) body[i] += (to[i] - body[i]) * k; };
      turn(them, their, their === 'speak');
      turn(me, my, my === 'talk');
    }

    function frame(now) {
      raf = requestAnimationFrame(frame);
      const dt = Math.min(0.05, (now - last) / 1000 || 0);
      last = now;
      if (document.hidden || !dt) return;
      clock += dt;
      shake = Math.max(0, shake - dt * 3.4);
      if (begun && !paused && !done) {
        // Small steps: a slow phone plays the same game as a fast one.
        const n = Math.ceil(dt * 60);
        for (let i = 0; i < n && !done; i++) tick(dt / n);
      }
      if (!paused) for (const b of [mine, theirs]) if (b) { b.age += dt; b.life -= dt; }
      if (mine?.life <= 0) mine = null;
      if (theirs?.life <= 0) theirs = null;
      if (burst && (burst.t += dt) > 0.6) burst = null;
      for (const b of bits) { b.life -= dt; b.x += b.vx * dt; b.y += b.vy * dt; if (!b.good) b.vy += 260 * dt; }
      bits = bits.filter((b) => b.life > 0);
      aid?.classList.toggle('in', s.help > 0 && !done);
      pose(dt);
      label();
      draw();
    }

    // Everything that is pressing right now: fingers by their id, keys by their name.
    const holds = new Set(), on = [];
    const listen = (t, ev, fn) => { t.addEventListener(ev, fn); on.push(() => t.removeEventListener(ev, fn)); };
    function press(id) {
      if (done) { if (clock - ended > 0.6) leave(); return; }
      if (!begun) { begun = true; how.style.visibility = 'hidden'; }
      paused = false;
      if (!holds.size) { since = Math.max(since, 1.5); cue('tap'); }
      holds.add(id);
    }
    const drops = (id) => holds.delete(id);
    function help() {
      if (!begun || paused || !word(s)) return;
      aid.setAttribute('aria-disabled', 'true');
      mine = speak(w[helper.trait], { gold: true, life: 2.2 });
      since = -0.6;
      cue('crew');
    }
    // Looking elsewhere stops the talk; the next press takes it up again.
    const pause = () => { holds.clear(); if (begun && !done) { paused = true; label(); } };

    listen(root, 'pointerdown', (e) => {
      if (e.button > 0) return;
      if (aid?.contains(e.target)) return help();
      e.preventDefault();
      try { root.setPointerCapture(e.pointerId); } catch { /* that finger is gone already */ }
      press(e.pointerId);
    });
    for (const ev of ['pointerup', 'pointercancel']) listen(window, ev, (e) => drops(e.pointerId));
    listen(root, 'contextmenu', (e) => e.preventDefault());
    if (aid) listen(aid, 'click', (e) => { if (e.detail === 0) help(); });
    const TALK = [' ', 'Enter', 'ArrowUp'];
    listen(window, 'keydown', (e) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { e.preventDefault(); if (aid && !e.repeat) help(); return; }
      if (!TALK.includes(e.key) || (document.activeElement === aid && e.key !== 'ArrowUp' && !s.helped)) return;
      e.preventDefault();
      if (!e.repeat) press(e.key);
    });
    listen(window, 'keyup', (e) => { if (TALK.includes(e.key)) drops(e.key); });
    listen(window, 'blur', pause);
    listen(document, 'visibilitychange', () => { if (document.hidden) pause(); });
    const ro = new ResizeObserver(size);
    for (const e of [root, top, low]) ro.observe(e); // the sign grows when the fonts arrive

    function finish(result) {
      if (live !== game) return;
      live = null;
      cancelAnimationFrame(raf); clearTimeout(timer); ro.disconnect(); on.forEach((f) => f()); root.remove();
      resolve(result);
    }
    const game = (live = { finish, begun: () => begun, state: s });
    size();
    ready([people.you, people.them, ...(mate ? [mate] : [])]).then(draw);
    raf = requestAnimationFrame(frame);
  });
}
