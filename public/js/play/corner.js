// Take a corner: a standoff in three to five exchanges. Read what they are about to do, answer it, and
// push the chalk line to their end of the street. Their body can lie; their shadow never does.
// Contract: play(host, opts) -> { outcome: 'won' | 'backed' | 'lost', edge: 0..3 } | null.

// ── Rules ──

export const INTENTS = ['step', 'reach', 'away', 'call'];
export const MOVES = ['back', 'bluff', 'push'];
const RIGHT = { step: 'back', reach: 'bluff', away: 'push', call: 'push' };
const END = 6;
const ROUNDS = 5;
const LEVELS = {
  easy: { time: 4600, feint: 0.3, dark: 0.2, from: 2 },
  medium: { time: 3400, feint: 0.6, dark: 0.55, from: 1 },
  hard: { time: 2600, feint: 0.7, dark: 0.65, from: 1 },
};
// A crew member steps in once. Each trait bends one round.
const HELP = {
  Muscle: 'push', Hothead: 'push', Smart: 'see', Careful: 'see', Driver: 'back', Greedy: 'bluff', Loyal: 'shield',
};

function rngOf(seed) {
  let a = (seed >>> 0) || 1;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function standoff({ seed = 1, odds = 50, level = 'medium' }) {
  const rng = rngOf(seed);
  const lv = LEVELS[level] || LEVELS.medium;
  const habit = INTENTS[Math.floor(rng() * 4)];
  const weights = { step: 3, reach: 3, away: 1.7, call: 1.7 };
  weights[habit] *= 2;
  const draw = (not) => {
    const all = INTENTS.filter((i) => i !== not);
    let r = rng() * all.reduce((s, i) => s + weights[i], 0);
    return all.find((i) => (r -= weights[i]) < 0) || all[0];
  };
  const g = {
    line: Math.max(-4, Math.min(4, Math.round((odds - 50) / 10))),
    round: 0, wrong: 0, force: 1, dark: false, time: lv.time, real: null, shown: null, history: [], outcome: null, habit,
  };
  g.start = g.line;
  g.next = () => {
    g.round += 1;
    g.real = draw(null);
    g.force = 1 + Math.floor(rng() * (g.round > 1 ? 3 : 2));
    // The street lamp dies now and then: no shadow to read, only their body and their habits.
    g.dark = g.round > lv.from && rng() < lv.dark;
    const lies = g.round > lv.from && rng() < lv.feint;
    g.shown = lies ? draw(g.real) : g.real;
    // Two signs with the same answer would be no lie at all.
    if (lies && RIGHT[g.shown] === RIGHT[g.real]) g.shown = rng() < 0.5 ? 'reach' : 'step';
    return g;
  };
  g.right = () => RIGHT[g.real];
  g.answer = (move, help) => {
    const saved = help && HELP[help] === move;
    const ok = move === RIGHT[g.real] || saved;
    let delta;
    if (ok) {
      delta = g.force;
    } else {
      g.wrong += 1;
      delta = -Math.max(1, g.force - (move ? 1 : 0));
      if (help && HELP[help] === 'shield') delta = 0;
    }
    g.line = Math.max(-END, Math.min(END, g.line + delta));
    g.history.push(g.real);
    if (g.line >= END) g.outcome = 'won';
    else if (g.line <= -END) g.outcome = 'lost';
    else if (g.round >= ROUNDS) g.outcome = g.line > 0 ? 'won' : 'backed';
    return { ok, delta, saved: !!saved && move !== RIGHT[g.real], feint: g.shown !== g.real };
  };
  g.edge = () => (g.outcome !== 'won' ? 0 : g.line < END ? 1 : Math.max(1, 3 - g.wrong));
  return g;
}

// ── Words ──

const T = {
  en: {
    back: 'Back off', bluff: 'Bluff', push: 'Push', leave: 'Walk away',
    leaveHint: 'Walk away and keep your people',
    how: 'The sign over their head is what comes next. Tap the move that carries it.',
    lesson: 'Careful: a body can lie. The shadow never does.',
    ready: 'Take your time with the first one.',
    beats: { back: 'beats a charge', bluff: 'beats a hand in the coat', push: 'beats a look away, or a call for backup' },
    seen: 'So far', us: 'You', mine: 'Yours now', dark: 'The lamp is out. No shadow to trust.',
    sign: { step: 'They charge', reach: 'Hand in the coat', away: 'They look away', call: 'They call for backup' },
    win: {
      step: 'They swing at air and stumble.', reach: 'The hand comes out empty.',
      away: 'Shoulder first. They never saw it.', call: 'No one is coming. You are.',
    },
    lose: {
      step: 'They ran right through that. A charge? Back off.',
      reach: 'That coat was all show. Next time, bluff.',
      away: 'They weren\'t even looking. That was the time to push.',
      call: 'Two more come round the corner. Push before the call.',
    },
    slow: 'Too slow. They took the step for you.', feint: 'The shadow knew:',
    tags: { push: 'Sure push', bluff: 'Sure bluff', back: 'Sure retreat', see: 'Reads them', shield: 'Takes a hit' },
    helps: { push: 'PUSH can\'t miss', bluff: 'BLUFF can\'t miss', back: 'BACK OFF can\'t miss', see: 'sees through it', shield: 'takes the hit for you' },
    won: 'The corner is yours', backed: 'You walk away', lost: 'They hold the corner',
    wonSub: 'They go home by the back streets.', backedSub: 'Everyone comes home tonight.', lostSub: 'You lost the street. Not the war.',
    open: 'Nobody\'s corner',
  },
  fr: {
    back: 'Reculer', bluff: 'Bluffer', push: 'Pousser', leave: 'Partir',
    leaveHint: 'Partir et garder les tiens',
    how: 'Le signe au-dessus de leur tête annonce le coup. Touche la réponse qui le porte.',
    lesson: 'Attention\u00a0: un corps peut mentir. L\'ombre, jamais.',
    ready: 'Pour le premier échange, prends ton temps.',
    beats: { back: 'bat une charge', bluff: 'bat une main dans le manteau', push: 'bat un regard ailleurs ou un appel à l\'aide' },
    seen: 'Déjà vu', us: 'Toi', mine: 'À toi, maintenant', dark: 'Le réverbère s\'éteint. Plus d\'ombre à croire.',
    sign: { step: 'Ils chargent', reach: 'La main dans le manteau', away: 'Ils regardent ailleurs', call: 'Ils appellent du renfort' },
    win: {
      step: 'Ils frappent dans le vide et trébuchent.', reach: 'La main ressort vide.',
      away: 'L\'épaule d\'abord. Ils n\'ont rien vu.', call: 'Personne ne vient. À part toi.',
    },
    lose: {
      step: 'Ils ont foncé droit devant. Contre une charge, recule.',
      reach: 'Ce manteau, c\'était du théâtre. La prochaine fois, bluffe.',
      away: 'Ils ne regardaient même pas. C\'était le moment de pousser.',
      call: 'Deux de plus tournent au coin. Pousse avant l\'appel.',
    },
    slow: 'Trop lent. Ils ont fait le pas à ta place.', feint: 'L\'ombre le savait\u00a0:',
    tags: { push: 'Poussée sûre', bluff: 'Bluff sûr', back: 'Recul sûr', see: 'Lit leur jeu', shield: 'Encaisse' },
    helps: { push: 'POUSSER ne rate pas', bluff: 'BLUFFER ne rate pas', back: 'RECULER ne rate pas', see: 'voit clair dans leur jeu', shield: 'prend le coup pour toi' },
    won: 'Le coin est à\u00a0toi', backed: 'Tu t\'en vas', lost: 'Ils gardent le coin',
    wonSub: 'Ils rentrent par les petites rues.', backedSub: 'Ce soir, tout le monde rentre.', lostSub: 'Une rue perdue. Pas la guerre.',
    open: 'Un coin sans maître',
  },
};

// ── Pictures ──

const svg = (d) => `<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const ICON = {
  step: svg('<path fill="currentColor" stroke-width="1.5" d="M12 1.5l2.6 6 5.6-3-1.7 6 5 2.5-5.5 2 2 6-5.7-2.7L12 22.5l-2.4-4.2L4 21l1.9-6L.5 13l5-2.5-1.7-6 5.6 3z"/>'),
  reach: svg('<path fill="currentColor" fill-rule="evenodd" stroke-width="1.5" d="M8 2 2 6v16h20V6l-6-4-4 8zM12 13h7v3.4h-7z"/>'),
  away: svg('<path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><path d="M4 20 20 4"/>'),
  call: svg('<path d="M4 9v6h4l6 5V4L8 9z"/><path d="M18 8c2 2 2 6 0 8"/>'),
  back: svg('<path d="M21 12H5M11 5l-7 7 7 7"/>'),
  bluff: svg('<path d="M4 5c5 2 11 2 16 0 0 8-2 14-8 14S4 13 4 5z"/><path d="M8 10h2M14 10h2M9 15c2-1 4-1 6 0"/>'),
  push: svg('<path d="M3 12h14M12 5l7 7-7 7"/><path d="M3 7v10"/>'),
  leave: svg('<path d="M3 12 12 4l9 8M6 10v10h12V10M12 20v-5"/>'),
};
const BEATS = { back: ['step'], bluff: ['reach'], push: ['away', 'call'] };

// A figure is ten joints, feet at 0, facing right. Poses blend into each other.
// hip neck head elbowF handF elbowB handB kneeF footF kneeB footB
export const P = {
  idle: [0, -47, 1, -79, 4, -92, 8, -63, 12, -48, -9, -63, -8, -47, 5, -24, 8, 0, -5, -24, -9, 0],
  step: [10, -44, 23, -72, 31, -84, 38, -76, 54, -80, 9, -82, 2, -96, 28, -30, 38, 0, -4, -26, -24, 0],
  reach: [0, -45, 2, -77, 7, -89, 24, -60, 6, -62, -17, -61, -7, -47, 11, -23, 16, 0, -10, -23, -17, 0],
  away: [-4, -47, -9, -79, -14, -92, 4, -62, 7, -47, -27, -84, -19, -98, 2, -24, 6, 0, -9, -24, -11, 0],
  call: [-2, -47, -3, -79, -1, -93, 17, -78, 8, -91, -16, -96, -22, -118, 5, -24, 9, 0, -7, -24, -12, 0],
  hit: [-8, -44, -20, -72, -29, -82, -4, -84, 10, -92, -34, -76, -44, -88, 8, -28, 18, -6, -14, -22, -22, 0],
  shove: [12, -45, 25, -73, 33, -84, 40, -76, 56, -78, 38, -68, 55, -70, 27, -29, 33, 0, -2, -25, -20, 0],
  show: [2, -48, 1, -81, 2, -95, 22, -74, 36, -62, -20, -74, -33, -62, 9, -25, 14, 0, -9, -25, -15, 0],
  dodge: [-12, -42, -21, -72, -20, -86, -4, -72, 8, -82, -30, -66, -20, -56, 2, -26, 10, 0, -22, -22, -30, 0],
  cheer: [0, -48, 0, -80, 2, -93, 15, -94, 20, -114, -15, -94, -20, -114, 5, -24, 9, 0, -5, -24, -9, 0],
};
const MINE = { push: 'shove', bluff: 'show', back: 'dodge' };

export const mix = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k);
const ease = (k) => 1 - (1 - k) ** 3;
const snap = (k) => { const s = 1.7; const x = k - 1; return x * x * ((s + 1) * x + s) + 1; };

function limb(c, pts) {
  c.beginPath();
  c.moveTo(pts[0], pts[1]);
  for (let i = 2; i < pts.length; i += 2) c.lineTo(pts[i], pts[i + 1]);
  c.stroke();
}

// One pass of the body; `grow` fattens it for the outline passes.
function body(c, j, o, grow, flat) {
  const ink = flat || o.ink;
  const cloth = flat || o.coat;
  const [hx, hy, nx, ny, x, y, efx, efy, hfx, hfy, ebx, eby, hbx, hby, kfx, kfy, ffx, ffy, kbx, kby, fbx, fby] = j;
  c.lineCap = c.lineJoin = 'round';
  c.strokeStyle = flat || o.legs;
  c.lineWidth = 10 + grow;
  limb(c, [hx - 2, hy, kbx, kby, fbx, fby - 4]);
  limb(c, [hx + 3, hy, kfx, kfy, ffx, ffy - 4]);
  c.strokeStyle = ink;
  c.lineWidth = 7 + grow;
  limb(c, [fbx - 1, fby - 3, fbx + 8, fby - 3]);
  limb(c, [ffx - 1, ffy - 3, ffx + 8, ffy - 3]);
  const sx = nx - 1;
  const sy = ny + 7;
  c.strokeStyle = cloth;
  c.lineWidth = 9 + grow;
  limb(c, [sx - 6, sy, ebx, eby, hbx, hby]);
  c.fillStyle = c.strokeStyle = cloth;
  c.lineWidth = 5 + grow;
  c.beginPath();
  c.moveTo(nx - 11, ny + 4);
  c.lineTo(nx + 9, ny + 4);
  c.lineTo(hx + 11, hy + 2);
  c.lineTo(hx + 14, hy + o.tail);
  c.lineTo(hx - 13, hy + o.tail);
  c.lineTo(hx - 10, hy);
  c.closePath();
  c.fill();
  c.stroke();
  if (!flat) {
    c.strokeStyle = o.ink;
    c.lineWidth = 1.8;
    limb(c, [nx + 3, ny + 6, hx + 4, hy + o.tail - 1]);
    c.strokeStyle = o.paper;
    c.lineWidth = 3.4;
    limb(c, [nx - 1, ny + 4, nx + 3, ny + 11, nx + 7, ny + 4]);
  }
  // The front arm crosses the coat, with its own ink edge so a hidden hand still reads.
  if (!flat) {
    c.strokeStyle = o.ink;
    c.lineWidth = 13;
    limb(c, [sx + 6, sy, efx, efy, hfx, hfy]);
  }
  if (o.carve) {
    c.globalCompositeOperation = 'destination-out';
    c.lineWidth = 15;
    limb(c, [sx + 6, sy, efx, efy, hfx, hfy]);
    c.globalCompositeOperation = 'source-over';
  }
  c.strokeStyle = cloth;
  c.lineWidth = 9 + grow;
  limb(c, [sx + 6, sy, efx, efy, hfx, hfy]);
  c.fillStyle = c.strokeStyle = flat || o.skin;
  c.lineWidth = grow;
  for (const [px, py, hide] of [[hbx, hby, false], [hfx, hfy, o.hidden]]) {
    if (hide && !flat) continue;
    c.beginPath();
    c.arc(px, py, 4.6 + grow / 2, 0, 7);
    c.fill();
  }
  c.beginPath();
  c.ellipse(x, y, 8 + grow / 2, 9.5 + grow / 2, 0, 0, 7);
  c.fill();
  const f = o.look;
  c.beginPath();
  c.moveTo(x + f * 6, y - 3 - grow / 3);
  c.lineTo(x + f * (12 + grow / 2), y + 2);
  c.lineTo(x + f * 6, y + 4 + grow / 3);
  c.fill();
  c.fillStyle = c.strokeStyle = flat || o.hatFill;
  c.lineWidth = 3 + grow;
  c.beginPath();
  if (o.hat === 'cap') {
    c.arc(x - f, y - 4, 8, Math.PI, 0);
    c.lineTo(x + f * 14, y - 3);
    c.lineTo(x - f * 8, y - 3);
  } else {
    c.moveTo(x - 14, y - 5);
    c.lineTo(x + 14, y - 5);
    c.moveTo(x - 8, y - 6);
    c.lineTo(x - 7, y - 15);
    c.quadraticCurveTo(x, y - 12, x + 7, y - 15);
    c.lineTo(x + 8, y - 6);
  }
  c.fill();
  c.stroke();
  if (!flat) {
    c.fillStyle = o.ink;
    c.beginPath();
    c.arc(x + f * 4, y, 1.5, 0, 7);
    c.fill();
  }
}

export function figure(c, x, y, s, dir, j, o, breath = 1) {
  c.save();
  c.translate(x, y);
  c.scale(s * dir, s * breath);
  body(c, j, o, 11, o.paper);
  body(c, j, o, 5.5, o.ink);
  body(c, j, o, 0, null);
  c.restore();
}

const css = `
.pl-corner{position:absolute;inset:0;display:grid;grid-template-rows:auto minmax(0,1fr) auto;overflow:hidden;background:var(--ink,#121110);color:var(--paper,#f6f1e3);font:400 16px/1.35 var(--body,Georgia,serif);touch-action:manipulation;user-select:none;-webkit-user-select:none;padding:env(safe-area-inset-top,0) 0 env(safe-area-inset-bottom,0)}
.pl-corner *{box-sizing:border-box}
.pl-corner button{font:800 15px/1.05 var(--label,sans-serif);letter-spacing:.04em;text-transform:uppercase;cursor:pointer;margin:0;border-radius:0}
.pl-corner-top{padding:8px 128px 8px 10px;position:relative;z-index:2}
.pl-corner-sign{min-height:58px;display:flex;align-items:center;gap:10px;padding:6px 12px 6px 8px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-bottom:5px solid var(--gang)}
.pl-corner-sign img{width:44px;height:44px;flex:none}
.pl-corner-sign b{display:block;font:italic 900 21px/1.05 var(--display,Georgia,serif);letter-spacing:-.01em;overflow-wrap:anywhere}
.pl-corner-sign span{display:block;font:700 14px/1.2 var(--label,sans-serif)}
.pl-corner-bar{position:absolute;left:10px;top:0;display:flex;align-items:center;gap:8px}
.pl-corner-leave{min-height:48px;padding:0 12px 0 9px;display:flex;align-items:center;gap:7px;background:var(--ink,#121110);color:inherit;border:2px solid var(--paper,#f6f1e3);font-size:14px!important}
.pl-corner-leave svg{width:22px;height:22px}
.pl-corner-scene{position:relative;min-height:0}
.pl-corner-scene canvas{position:absolute;inset:0;width:100%;height:100%;display:block}
.pl-corner-seen{display:flex;align-items:center;gap:3px;font:800 14px/1 var(--label,sans-serif);color:var(--ink,#121110);background:var(--paper,#f6f1e3);padding:4px 6px}
.pl-corner-seen i{width:22px;height:22px;display:grid;place-items:center;background:rgba(18,17,16,.12)}
.pl-corner-seen i.on{background:none}
.pl-corner-seen svg{width:20px;height:20px;display:block}
.pl-corner-end{position:absolute;left:50%;top:12px;width:min(88%,430px);transform:translate(-50%) rotate(-3deg);padding:12px 16px 14px;text-wrap:balance;text-align:center;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:3px solid var(--ink,#121110);box-shadow:9px 9px 0 var(--ink,#121110);animation:pl-corner-slam .3s cubic-bezier(.2,1.4,.4,1) both}
.pl-corner-end b{display:block;font:italic 900 34px/1 var(--display,Georgia,serif);letter-spacing:-.02em}
.pl-corner-end.won{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-corner-end span{display:block;margin-top:6px;font-size:17px}
@keyframes pl-corner-slam{from{opacity:0;transform:translate(-50%) rotate(-9deg) scale(1.9)}}
.pl-corner-low{position:relative;z-index:2;padding:8px 10px 10px;display:grid;gap:8px;width:100%;max-width:640px;margin:0 auto}
.pl-corner-say{min-height:44px;display:grid;place-items:center;text-align:center;font-size:17px;line-height:1.25;text-wrap:balance}
.pl-corner-say.good{color:#ffd98a}
.pl-corner-say.bad{color:#ffb3a8}
.pl-corner-fuse{height:8px;background:rgba(246,241,227,.22)}
.pl-corner-fuse i{display:block;height:100%;background:var(--red,#c8201a);transform-origin:0 0}
.pl-corner-moves{display:grid;grid-template-columns:repeat(3,1fr);gap:8px}
.pl-corner-moves button{min-height:82px;padding:8px 4px 6px;display:grid;place-items:center;gap:4px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:0;border-bottom:6px solid var(--ink-2,#3d3a35);transition:transform .09s}
.pl-corner-moves button>svg{width:22px;height:22px}
.pl-corner-moves small{display:flex;gap:5px}
.pl-corner-moves small svg{width:28px;height:26px;padding:2px 3px;border:2px solid currentColor}
.pl-corner-moves svg.tip{animation:pl-corner-tip .7s ease-in-out infinite alternate;background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
@keyframes pl-corner-tip{to{transform:scale(1.18)}}
.pl-corner-moves button:active{transform:translateY(3px)}
.pl-corner-moves button.sure{background:var(--gold2,#ffd98a)}
.pl-corner-moves button.pick{background:var(--red,#c8201a);color:var(--paper,#f6f1e3)}
.pl-corner-moves button.pick small{color:inherit}
.pl-corner-moves.off button:not(.pick){opacity:.45}
.pl-corner-crew{display:grid;grid-auto-flow:column;grid-auto-columns:1fr;gap:8px}
.pl-corner-crew button{min-height:52px;min-width:0;padding:0 4px 0 0;display:flex;align-items:center;gap:7px;text-align:left;background:none;color:inherit;border:1.5px solid rgba(246,241,227,.5);text-transform:none!important;letter-spacing:0!important}
.pl-corner-crew i{width:38px;align-self:stretch;flex:none;background:#cdbf9c 50% 12%/205% no-repeat}
.pl-corner-crew button>span:first-child{padding-left:9px}
.pl-corner-crew b{display:block;font-size:14px;line-height:1.1}
.pl-corner-crew span{display:block;font:600 14px/1.1 var(--label,sans-serif);opacity:.85}
.pl-corner-crew.used button:not(.in){opacity:.35}
.pl-corner-crew button.in{background:#ffd98a;color:var(--ink,#121110);opacity:1}
.pl-corner button:focus-visible{outline:3px solid #ffd98a;outline-offset:2px}
@media (max-width:340px){.pl-corner-crew i{width:24px!important}.pl-corner-crew button{gap:4px!important}}
@media (max-width:480px){.pl-corner-bar{flex-direction:column;align-items:flex-start;gap:4px}.pl-corner-seen{gap:2px;padding:3px 4px}.pl-corner-seen i{width:20px}}
@media (max-height:700px) and (orientation:portrait){.pl-corner-moves button{min-height:70px}.pl-corner-crew button{min-height:48px}.pl-corner-crew i{width:34px}}
@media (orientation:landscape) and (max-height:520px){.pl-corner{grid-template:auto minmax(0,1fr)/minmax(0,1fr) minmax(330px,46%)}.pl-corner-top{grid-column:1/-1;padding-top:4px;padding-bottom:4px}.pl-corner-sign img{width:34px;height:34px}.pl-corner-low{align-content:center;padding:4px 10px}.pl-corner-moves button{min-height:62px}.pl-corner-crew button{gap:5px}.pl-corner-crew i{width:28px}}
@media (min-width:900px) and (min-height:600px){.pl-corner-bar{left:calc(50% - 310px)}.pl-corner-top{width:100%;max-width:640px;margin:0 auto;padding-right:10px}.pl-corner-crew button{min-height:56px}}
@media (prefers-reduced-motion:reduce){.pl-corner-end,.pl-corner-moves svg.tip{animation:none}}
`;

let live = null;

/** Closes the game at once; its promise resolves with null. */
export function stop() {
  live?.(null);
}

export function play(host, opts = {}) {
  stop();
  const w = T[opts.lang] || T.en;
  const still = !!opts.still;
  const cue = (n) => { try { opts.cue?.(n); } catch { /* sound is a bonus */ } };
  const g = standoff(opts);
  const gang = opts.holder?.color || '#6d6a63';
  const crew = (opts.crew || []).filter((m) => HELP[m.trait]).slice(0, 3);
  const css1 = (n, d) => getComputedStyle(host).getPropertyValue(n).trim() || d;
  const INK = css1('--ink', '#121110');
  const PAPER = css1('--paper', '#f6f1e3');
  const RED = css1('--red', '#c8201a');
  const LABEL = css1('--label', 'sans-serif');

  if (!document.getElementById('pl-corner-css')) {
    const st = document.createElement('style');
    st.id = 'pl-corner-css';
    st.textContent = css;
    document.head.append(st);
  }
  const root = document.createElement('div');
  root.className = 'pl-corner';
  root.style.setProperty('--gang', gang);
  root.innerHTML = `
    <div class="pl-corner-top">
      <div class="pl-corner-sign"><div><b></b><span></span></div></div>
    </div>
    <div class="pl-corner-scene"><canvas></canvas><div class="pl-corner-bar">
      <button type="button" class="pl-corner-leave" title="${w.leaveHint}">${ICON.leave}${w.leave}</button><div class="pl-corner-seen" role="img" aria-label="${w.seen}"></div></div></div>
    <div class="pl-corner-low">
      <p class="pl-corner-say" role="status" style="margin:0"></p>
      <div class="pl-corner-fuse"><i></i></div>
      <div class="pl-corner-moves">${MOVES.map((m) => `
        <button type="button" data-m="${m}" aria-label="${w[m]}, ${w.beats[m]}">${ICON[m]}<span>${w[m]}</span><small>${BEATS[m].map((i) => ICON[i]).join('')}</small></button>`).join('')}
      </div>
      <div class="pl-corner-crew"></div>
    </div>`;
  const $ = (q) => root.querySelector(q);
  $('.pl-corner-sign b').textContent = opts.name || '';
  $('.pl-corner-sign span').textContent = opts.holder?.name || w.open;
  if (opts.holder?.logo) {
    const im = new Image();
    im.src = /[/.]/.test(opts.holder.logo) ? opts.holder.logo : `/logos/${opts.holder.logo}.svg`;
    im.alt = '';
    im.onerror = () => im.remove();
    $('.pl-corner-sign').prepend(im);
  }
  const crewBox = $('.pl-corner-crew');
  crew.forEach((m, i) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.dataset.c = i;
    if (m.face) {
      const im = document.createElement('i');
      im.style.backgroundImage = `url("${/[/.]/.test(m.face) ? m.face : `/cast/${m.face}.webp`}")`;
      b.append(im);
    }
    const tx = document.createElement('span');
    tx.innerHTML = '<b></b><span></span>';
    tx.firstChild.textContent = m.name.split(' ')[0];
    tx.lastChild.textContent = w.tags[HELP[m.trait]];
    b.append(tx);
    crewBox.append(b);
  });
  if (!crew.length) crewBox.remove();
  host.append(root);

  const cv = $('canvas');
  const c = cv.getContext('2d');
  const say = (text, tone = '') => {
    const e = $('.pl-corner-say');
    e.textContent = text;
    e.className = `pl-corner-say ${tone}`;
  };
  const moves = $('.pl-corner-moves');
  const fuse = $('.pl-corner-fuse i');

  // ── State the picture is drawn from ──
  let W = 0;
  let H = 0;
  let bricks = null;
  const dark = document.createElement('canvas');
  let phase = 'in';
  let helper = null;
  let used = false;
  let touched = false;
  let left = g.time;
  let hold = 0;
  let shake = 0;
  let burst = null;
  let lamp = 1;
  let lampTo = 1;
  let shown = null;
  let line = g.line;
  let lineFrom = g.line;
  let lineK = 1;
  let last = 0;
  let raf = 0;
  let clock = 0;
  let zoom = 1;
  let full = g.time;
  let leaving = false;
  let taught = !opts.first;
  const timers = new Set();
  const actor = (pose) => ({ from: P[pose], to: P[pose], k: 1, pose, x: 0 });
  const them = actor('idle');
  const shade = actor('idle');
  const me = actor('idle');
  const pose = (a, name, at = 0) => {
    a.from = now(a);
    a.to = P[name];
    a.pose = name;
    a.k = still ? 1 : at;
  };
  const now = (a) => mix(a.from, a.to, a.k >= 1 ? 1 : snap(a.k));

  // Timers live on the game's own clock, so a hidden tab or a freeze holds everything.
  const later = (ms, f) => { const t = { at: clock + ms, f }; timers.add(t); return t; };

  function size() {
    const r = cv.getBoundingClientRect();
    if (!r.width || !r.height) return;
    const d = Math.min(2, window.devicePixelRatio || 1);
    W = r.width;
    H = r.height;
    cv.width = W * d;
    cv.height = H * d;
    c.setTransform(d, 0, 0, d, 0, 0);
    paintWall(d);
  }

  // The wall, its bricks and the lamplight, painted once.
  function paintWall(d) {
    bricks = document.createElement('canvas');
    bricks.width = W * d;
    bricks.height = H * d;
    dark.width = W * d;
    dark.height = H * d;
    const b = bricks.getContext('2d');
    b.scale(d, d);
    b.fillStyle = '#cdbf9c';
    b.fillRect(0, 0, W, H);
    b.strokeStyle = 'rgba(18,17,16,.13)';
    b.lineWidth = 1.5;
    b.beginPath();
    for (let y = 8, n = 0; y < H; y += 17, n++) {
      b.moveTo(0, y);
      b.lineTo(W, y);
      for (let x = n % 2 ? 0 : 21; x < W; x += 42) {
        if ((x * 7 + n * 13) % 5 < 3) { b.moveTo(x, y); b.lineTo(x, y + 17); }
      }
    }
    b.stroke();
    // Halftone night closing in round the lamplight.
    const { cx, cy, r } = light();
    b.fillStyle = INK;
    for (let y = 0; y < H + 6; y += 6) {
      for (let x = (y / 6) % 2 ? 3 : 0; x < W + 6; x += 6) {
        const e = (Math.hypot((x - cx) * 0.72, y - cy) - r) / (r * 0.5);
        if (e <= 0) continue;
        b.beginPath();
        b.arc(x, y, Math.min(4.9, e * 5), 0, 7);
        b.fill();
      }
    }
  }
  const scale = () => Math.min(H / 178, W / 215, 2.5);
  const floor = () => H - Math.max(46, H * 0.15);
  const light = () => ({ cx: W * 0.5, cy: floor() - 72 * scale(), r: 92 * scale() });
  // How far each side stands from the middle of the street.
  const side = () => Math.min(W * 0.3, 88 * scale());

  const COAT = { ink: INK, paper: PAPER, legs: '#2b2926', tail: 17 };
  function draw() {
    if (!W) return;
    const s = scale();
    const y0 = floor();
    const mid = W / 2;
    const step = Math.min(W * 0.022, 13);
    c.save();
    if (shake > 0 && !still) c.translate(Math.sin(shake * 90) * 5 * shake, Math.cos(shake * 70) * 3 * shake);
    // The street closes in while the clock runs.
    if (zoom > 1) { c.translate(mid, y0); c.scale(zoom, zoom); c.translate(-mid, -y0); }
    c.drawImage(bricks, 0, 0, W, H);
    if (lamp < 1) { c.fillStyle = `rgba(18,17,16,${(1 - lamp) * 0.62})`; c.fillRect(-9, -9, W + 18, H + 18); }

    // The street lamp: when it dies, so does the shadow.
    const { cx, cy, r } = light();
    const ly = cy - r - 34;
    if (ly > 40) {
      c.strokeStyle = c.fillStyle = PAPER;
      c.lineWidth = 2;
      limb(c, [cx, -9, cx, ly]);
      c.beginPath();
      c.moveTo(cx - 7, ly); c.lineTo(cx + 7, ly); c.lineTo(cx + 25, ly + 17); c.lineTo(cx - 25, ly + 17);
      c.fill();
      c.fillStyle = lamp > 0.5 ? '#ffd98a' : '#4a4640';
      c.beginPath();
      c.arc(cx, ly + 18, 9, 0, Math.PI);
      c.fill();
    }

    // Their shadow, thrown big on the wall between you: the truth.
    if (lamp > 0.05) {
      const k = dark.getContext('2d');
      const d = dark.width / W;
      k.setTransform(d, 0, 0, d, 0, 0);
      k.clearRect(0, 0, W, H);
      k.translate(mid + 10 * s + line * step, y0 - 2 * s);
      k.scale(-s * 1.22, s * 1.22);
      body(k, now(shade), { tail: 17, hat: 'fedora', look: shade.pose === 'away' ? -1 : 1, carve: true }, 2, '#352f29');
      if (shade.pose === 'call') arcs(k, 18, -92, '#352f29');
      c.globalAlpha = 0.9 * lamp;
      c.drawImage(dark, 0, 0, W, H);
      c.globalAlpha = 1;
    }

    if (burst && burst.t < 1 && !still) flash(burst);
    // The street: your ground, theirs, and the chalk line between.
    c.fillStyle = INK;
    c.fillRect(-9, y0 + 5, W + 18, H);
    const x0 = Math.max(22, mid - 270);
    const x1 = W - x0;
    const lx = x0 + ((line + END) / (END * 2)) * (x1 - x0);
    const ty = y0 + (H - y0) * 0.5 - 1;
    const th = 20;
    c.fillStyle = RED;
    c.fillRect(x0, ty, lx - x0, th);
    c.fillStyle = gang;
    c.fillRect(lx, ty, x1 - lx, th);
    // Hatching keeps their ground apart from yours even when their colour is close to red.
    c.save();
    c.beginPath();
    c.rect(lx, ty, x1 - lx, th);
    c.clip();
    c.strokeStyle = 'rgba(18,17,16,.38)';
    c.lineWidth = 3;
    c.beginPath();
    for (let x = x0 - th; x < x1; x += 9) { c.moveTo(x, ty + th); c.lineTo(x + th, ty); }
    c.stroke();
    c.restore();
    // What this exchange is worth, either way.
    if (phase === 'read') {
      const u = (x1 - x0) / (END * 2);
      const f = Math.min(g.force, END - g.line) * u;
      const b = Math.min(Math.max(1, g.force - 1), END + g.line) * u;
      c.globalAlpha = still ? 0.5 : 0.36 + 0.24 * Math.sin(clock / 170);
      c.fillStyle = PAPER;
      c.fillRect(lx, ty, f, th);
      c.fillStyle = INK;
      c.fillRect(lx - b, ty, b, th);
      c.globalAlpha = 1;
    }
    c.strokeStyle = 'rgba(18,17,16,.55)';
    c.lineWidth = 2;
    c.beginPath();
    for (let i = 1; i < END * 2; i++) { const x = x0 + (i / (END * 2)) * (x1 - x0); c.moveTo(x, ty); c.lineTo(x, ty + th); }
    c.stroke();
    c.strokeStyle = PAPER;
    c.lineWidth = 2.5;
    c.strokeRect(x0, ty, x1 - x0, th);
    c.fillStyle = PAPER;
    c.font = `800 14px ${LABEL}`;
    if (lx - x0 > 58) c.fillText(w.us.toUpperCase(), x0 + 8, ty + th / 2 + 5);
    c.fillRect(lx - 3.5, ty - 7, 7, th + 14);
    c.beginPath();
    c.moveTo(lx - 10, ty - 12); c.lineTo(lx + 10, ty - 12); c.lineTo(lx, ty);
    c.fill();

    // The two others keep to the edge of the light.
    const tx = Math.min(W - 34 * s, mid + side() + line * step) + them.x * s;
    const px = Math.max(30 * s, mid - side() * 1.03 + line * step) + me.x * s;
    const breath = still ? 1 : 1 + Math.sin(clock / 260) * 0.011;
    for (const [dx, hat, sc] of [[33, 'cap', 0.84], [54, 'fedora', 0.78]]) {
      figure(c, tx + dx * s, y0 - 4, s * sc, -1, P[g.outcome === 'won' ? 'away' : 'idle'], { ...COAT, coat: '#4a4640', skin: '#b89a78', hat, hatFill: '#2b2926', look: g.outcome === 'won' ? -1 : 1 });
    }
    figure(c, px - 35 * s, y0 - 3, s * 0.84, 1, P.idle, { ...COAT, coat: '#4a4640', skin: '#c9a27c', hat: 'cap', hatFill: '#2b2926', look: 1 });
    if (burst) drawBurst(burst);
    figure(c, tx, y0, s, -1, now(them), { ...COAT, coat: gang, skin: '#d8b088', hat: 'fedora', hatFill: '#2b2926', look: them.pose === 'away' ? -1 : 1, hidden: them.pose === 'reach' }, breath);
    if (them.pose === 'call' && phase !== 'hit') { c.save(); c.translate(tx, y0); c.scale(-s, s); arcs(c, 18, -92, PAPER); c.restore(); }
    figure(c, px, y0 + 3, s, 1, now(me), { ...COAT, coat: RED, skin: '#d8b088', hat: 'cap', hatFill: INK, look: 1 }, 2 - breath);
    if (burst) count(burst);
    if (shown && (phase === 'read' || phase === 'in')) bubble(tx - 4 * s, y0 - 128 * s, s);
    c.restore();
  }
  function arcs(k, x, y, col) {
    k.strokeStyle = col;
    k.lineWidth = 3;
    k.lineCap = 'round';
    for (const r of [7, 13, 19]) { k.beginPath(); k.arc(x - 4, y, r, -0.7, 0.7); k.stroke(); }
  }
  // Over the leader's head: what the body says, and how much they put into it.
  const icons = {};
  for (const i of INTENTS) {
    const im = new Image();
    im.onload = () => draw();
    im.src = `data:image/svg+xml,${encodeURIComponent(ICON[i].replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96"').replaceAll('currentColor', INK))}`;
    icons[i] = im;
  }
  function bubble(x, y) {
    const bw = 62;
    const bh = 58;
    // Kept on screen while the picture closes in.
    const bx = Math.min(W / 2 + (W / 2 - 5) / zoom - bw, x - bw / 2);
    const by = Math.max(floor() - (floor() - 5) / zoom, y - bh);
    c.fillStyle = PAPER;
    c.strokeStyle = INK;
    c.lineWidth = 3;
    c.beginPath();
    c.rect(bx, by, bw, bh);
    c.fill();
    c.stroke();
    c.beginPath();
    c.moveTo(bx + 22, by + bh - 1); c.lineTo(bx + 30, by + bh + 12); c.lineTo(bx + 38, by + bh - 1);
    c.fill();
    if (icons[shown].complete) c.drawImage(icons[shown], bx + 14, by + 4, 34, 34);
    for (let i = 0; i < 3; i++) {
      c.fillStyle = i < g.force ? RED : 'rgba(18,17,16,.18)';
      c.fillRect(bx + 9 + i * 15.5, by + 42, 13, 9);
    }
  }
  // The frozen instant: the whole wall turns to print, every line pointing at the blow.
  function flash(b) {
    c.fillStyle = b.good ? PAPER : RED;
    c.fillRect(-9, -9, W + 18, H + 18);
    c.fillStyle = b.good ? RED : INK;
    for (let i = 0; i < 26; i++) {
      const a = (i / 26) * Math.PI * 2 + (i % 3) * 0.05;
      const d = (0.02 + ((i * 7) % 5) * 0.008);
      const n = (70 + ((i * 29) % 40)) * scale();
      c.beginPath();
      c.moveTo(b.x + Math.cos(a) * n, b.y + Math.sin(a) * n);
      c.lineTo(b.x + Math.cos(a - d) * 2000, b.y + Math.sin(a - d) * 2000);
      c.lineTo(b.x + Math.cos(a + d) * 2000, b.y + Math.sin(a + d) * 2000);
      c.fill();
    }
  }
  function drawBurst(b) {
    const k = still ? 0.8 : 0.72 + 0.28 * ease(Math.min(1, b.t / 200));
    const s = scale() * (0.72 + 0.16 * Math.abs(b.n));
    c.save();
    c.translate(b.x, b.y);
    c.globalAlpha = Math.max(0, 1 - Math.max(0, b.t - 330) / 260);
    for (const [grow, col] of [[7, INK], [0, b.good ? PAPER : RED]]) {
      c.fillStyle = col;
      c.beginPath();
      for (let i = 0; i < 24; i++) {
        const q = ((i % 2 ? 36 : 60 + ((i * 37) % 19)) * s + grow) * k;
        const a = (i / 24) * Math.PI * 2 + 0.1;
        c.lineTo(Math.cos(a) * q, Math.sin(a) * q);
      }
      c.fill();
    }
    c.fillStyle = b.good ? RED : INK;
    for (let i = 0; i < 80; i++) {
      const d = (19 + i * 0.36) * s * k;
      c.beginPath();
      c.arc(Math.cos(i * 2.4) * d, Math.sin(i * 2.4) * d, Math.max(0.5, 2.7 - i * 0.028) * s, 0, 7);
      c.fill();
    }
    c.restore();
  }
  // How far the line moved, slammed over the blow.
  function count(b) {
    if (!b.n) return;
    c.save();
    c.translate(b.x, b.y);
    c.rotate(-0.12);
    c.globalAlpha = Math.max(0, 1 - Math.max(0, b.t - 480) / 200);
    c.font = `italic 900 ${Math.round(36 * Math.min(1.7, scale()))}px ${LABEL}`;
    c.textAlign = 'center';
    c.textBaseline = 'middle';
    c.lineJoin = 'round';
    const t = `${b.n > 0 ? '+' : '\u2212'}${Math.abs(b.n)}`;
    c.strokeStyle = b.good ? PAPER : INK;
    c.lineWidth = 9;
    c.strokeText(t, 0, 0);
    c.fillStyle = b.good ? RED : PAPER;
    c.fillText(t, 0, 0);
    c.restore();
  }

  // ── Play ──
  return new Promise((resolve) => {
    const finish = (r) => {
      if (live !== finish) return;
      live = null;
      cancelAnimationFrame(raf);
      ro.disconnect();
      document.removeEventListener('keydown', key, true);
      document.removeEventListener('visibilitychange', wake);
      root.remove();
      resolve(r);
    };
    live = finish;

    // What they really did so far, and how many exchanges are left.
    function seen() {
      $('.pl-corner-seen').innerHTML = Array.from({ length: ROUNDS }, (_, i) => (g.history[i] ? `<i class="on">${ICON[g.history[i]]}</i>` : '<i></i>')).join('');
    }

    function next() {
      if (leaving) return end(true);
      g.next();
      phase = 'read';
      helper = null;
      left = full = g.time;
      shown = g.shown;
      lampTo = g.dark ? 0 : 1;
      pose(them, g.shown);
      pose(shade, g.real);
      pose(me, 'idle');
      them.x = me.x = 0;
      burst = null;
      moves.className = 'pl-corner-moves';
      moves.querySelectorAll('button').forEach((b) => (b.className = ''));
      fuse.style.transform = 'scaleX(1)';
      if (g.round === 1) {
        say(opts.first ? w.how : `${w.sign[g.shown]}. ${w.ready}`);
        if (opts.first) moves.querySelectorAll('small svg')[INTENTS.indexOf(g.real)].classList.add('tip');
      } else if (!taught && !g.dark) {
        taught = true;
        left = full = g.time + 2200;
        say(w.lesson);
      } else say(g.dark ? w.dark : `${w.sign[g.shown]}…`);
      seen();
      if (g.dark) cue('lamp');
    }

    function answer(m) {
      if (phase !== 'read') return;
      touched = true;
      phase = 'hit';
      const r = g.answer(m, helper);
      moves.querySelector('.tip')?.classList.remove('tip');
      moves.classList.add('off');
      if (m) moves.querySelector(`[data-m=${m}]`).classList.add('pick');
      const s = scale();
      // What they really meant comes out now, and yours meets it.
      pose(them, g.real, 0.35);
      pose(me, m ? MINE[m] : 'hit', 0.35);
      if (g.real === 'step') them.x = -26;
      if (m === 'push') me.x = 26;
      later(still ? 0 : 130, () => {
        const good = r.ok;
        if (good) pose(them, 'hit', 0.3); else if (r.delta < 0) pose(me, 'hit', 0.3);
        burst = { x: W / 2 + side() * (good ? 0.62 : -0.62) + line * 8, y: floor() - 70 * s, good, t: 0, n: r.delta };
        hold = still ? 0 : 90;
        shake = 1;
        cue(good ? 'hit' : 'miss');
        lampTo = 1;
        lineFrom = line;
        lineK = still ? 1 : 0;
        line = still ? g.line : line;
        const lied = r.feint && m && !g.dark;
        say(!m ? w.slow : good ? w.win[g.real] : lied ? `${w.feint} ${w.sign[g.real][0].toLowerCase()}${w.sign[g.real].slice(1)}.` : w.lose[g.real], good ? 'good' : 'bad');
        seen();
        phase = 'after';
        later(g.outcome ? 560 : r.ok ? 900 : 1350, () => (g.outcome ? end() : next()));
      });
    }

    function end(walked) {
      phase = 'end';
      shown = null;
      lampTo = 1;
      $('.pl-corner-bar').remove();
      if (walked) g.outcome = 'backed';
      const o = g.outcome;
      pose(me, o === 'won' ? 'cheer' : o === 'lost' ? 'hit' : 'away');
      pose(them, o === 'won' ? 'away' : 'show');
      pose(shade, o === 'won' ? 'away' : 'show');
      moves.classList.add('off');
      const e = document.createElement('div');
      e.className = `pl-corner-end ${o}`;
      e.innerHTML = '<b></b><span></span>';
      e.firstChild.textContent = w[o];
      e.lastChild.textContent = w[`${o}Sub`];
      $('.pl-corner-scene').append(e);
      cue(o);
      if (o === 'won') {
        root.style.setProperty('--gang', RED);
        $('.pl-corner-sign span').textContent = w.mine;
      }
      later(1100, () => finish({ outcome: o, edge: g.edge() }));
    }

    function call(i) {
      if (phase !== 'read' || used || !crew[i]) return;
      used = touched = true;
      helper = crew[i].trait;
      const h = HELP[helper];
      crewBox.classList.add('used');
      crewBox.children[i].classList.add('in');
      const sure = h === 'see' ? g.right() : h;
      if (h !== 'shield') moves.querySelector(`[data-m=${sure}]`).classList.add('sure');
      if (h === 'see') {
        shown = g.real;
        pose(them, g.real);
        lampTo = 1;
      }
      // A second look is worth a moment more.
      left = Math.min(full, left + 900);
      say(`${crew[i].name.split(' ')[0]} : ${w.helps[h]}.`.replace(' :', opts.lang === 'fr' ? '\u00a0:' : ':'), 'good');
      cue('crew');
    }

    function leave() {
      if (phase === 'end') return;
      if (!touched && g.round <= 1) return finish(null);
      if (phase === 'read') end(true);
      else leaving = true;
    }

    root.addEventListener('pointerdown', (e) => {
      const b = e.target.closest('button');
      if (e.button > 0) return;
      if (b?.dataset.m) answer(b.dataset.m);
      else if (b?.dataset.c) call(+b.dataset.c);
      else if (!b && phase === 'end') finish({ outcome: g.outcome, edge: g.edge() });
    });
    // Screen readers and keyboards click without a pointer; the phase guard drops the double.
    root.addEventListener('click', (e) => {
      const b = e.target.closest('button');
      if (!b) return;
      if (b.classList.contains('pl-corner-leave')) leave();
      else if (e.detail === 0 && b.dataset.m) answer(b.dataset.m);
      else if (e.detail === 0 && b.dataset.c) call(+b.dataset.c);
    });
    const KEYS = { 1: 'back', 2: 'bluff', 3: 'push', ArrowLeft: 'back', ArrowUp: 'bluff', ArrowDown: 'bluff', ArrowRight: 'push' };
    const key = (e) => {
      if (e.repeat) return;
      const m = KEYS[e.key];
      if (m) answer(m);
      else if (/^[4-6]$/.test(e.key)) call(+e.key - 4);
      else if (e.key === 'Escape') leave();
      else return;
      e.preventDefault();
      e.stopPropagation();
    };
    document.addEventListener('keydown', key, true);

    const wake = () => { last = 0; };
    document.addEventListener('visibilitychange', wake);

    const frame = (t) => {
      raf = requestAnimationFrame(frame);
      const dt = last ? Math.min(50, t - last) : 0;
      last = t;
      if (document.hidden || !dt) return;
      if (hold > 0) { hold -= dt; draw(); return; }
      clock += dt;
      for (const a of [them, shade, me]) a.k = Math.min(1, a.k + dt / 210);
      shake = Math.max(0, shake - dt / 130);
      if (burst) burst.t += dt;
      lamp += Math.sign(lampTo - lamp) * Math.min(Math.abs(lampTo - lamp), dt / (still ? 1 : 170));
      if (lineK < 1) { lineK = Math.min(1, lineK + dt / 340); line = lineFrom + (g.line - lineFrom) * snap(lineK); } else line = g.line;
      if (phase === 'read' && touched) {
        left -= dt;
        fuse.style.transform = `scaleX(${Math.max(0, left / full)})`;
        if (left <= 0) answer(null);
      }
      for (const x of [...timers]) if (x.at <= clock) { timers.delete(x); x.f(); }
      const z = phase === 'read' && touched && !still ? 1 + 0.07 * (1 - left / full) : 1;
      zoom += (z - zoom) * Math.min(1, dt / 90);
      if (phase === 'end') { if (g.outcome === 'won') them.x += dt * 0.11; else me.x -= dt * (g.outcome === 'lost' ? 0.05 : 0.09); }
      if (live === finish) draw();
    };
    const ro = new ResizeObserver(() => { size(); draw(); });
    ro.observe(cv);
    size();
    next();
    draw();
    raf = requestAnimationFrame(frame);
  });
}
