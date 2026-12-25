// One short scene per energy action, on a cut-out panel above the result text.
// `actStart` plays the wait (dice in the cup, blinds half up) the moment the button is tapped;
// `actEnd` resolves it with what really happened. A tap anywhere, or any key, ends it at once and
// still does what it was meant to do: nothing here takes input. Purely visual, so hidden from
// screen readers: the result is read out from the message as before.

import { cue } from './sound.js';

const INK = '#121110', PAPER = '#f6f1e3', SHADE = '#e9e0c8', RED = '#c8201a', GOLD = '#b8860b';
const NIGHT = '#26231f';
const WAIT = 420; // The least time the wait shows, so a fast answer doesn't flash by.
const SHOW = 1450;
const still = matchMedia('(prefers-reduced-motion: reduce)');
const snap = 'cubic-bezier(.2,1.5,.4,1)', out = 'cubic-bezier(.16,1,.3,1)', fall = 'cubic-bezier(.5,0,.9,.6)';
let live = null;

// ── Drawing ──
const g = (k, inner, o = '50% 50%') => `<g data-k="${k}" style="transform-origin:${o}">${inner}</g>`;
const at = (x, y, inner) => `<g transform="translate(${x} ${y})">${inner}</g>`;
const box = (x, y, w, h, fill, more = '') => `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${fill}" ${more}/>`;
const line = `stroke="${INK}" stroke-width="4" stroke-linejoin="round" stroke-linecap="round"`;
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const bricks = (() => {
  let d = '';
  for (let y = 0; y < 8; y++) for (let x = -1; x < 9; x++) d += `M${x * 46 + (y % 2) * 23} ${y * 17}h40v11h-40z`;
  return `<path d="${d}" fill="${PAPER}" opacity=".07"/>`;
})();
const dots = `<circle cx="180" cy="96" r="150" fill="url(#act-dots)"/>`;
const burst = (r, fill) => {
  let p = '';
  for (let i = 0; i < 22; i++) {
    const a = (i / 22) * Math.PI * 2, d = i % 2 ? r * 0.58 : r;
    p += `${(Math.cos(a) * d).toFixed(1)},${(Math.sin(a) * d).toFixed(1)} `;
  }
  return `<polygon points="${p}" fill="${fill}" ${line}/>`;
};

const PIPS = [[], [4], [0, 8], [0, 4, 8], [0, 2, 6, 8], [0, 2, 4, 6, 8], [0, 2, 3, 5, 6, 8]];
const face = (n) => box(-25, -25, 50, 50, PAPER, `rx="8" ${line}`)
  + PIPS[n].map((i) => `<circle cx="${(i % 3) * 14 - 14}" cy="${Math.floor(i / 3) * 14 - 14}" r="5" fill="${n === 1 ? RED : INK}"/>`).join('');
const knife = `<path d="M-8-26h16v44q-3 12-8 20-5-8-8-20z" fill="${SHADE}" ${line}/><path d="M0-24v44" stroke="${INK}" stroke-width="2"/>`
  + box(-16, -33, 32, 8, GOLD, line) + box(-7, -68, 14, 35, RED, `rx="5" ${line}`);
const bill = box(-34, -18, 68, 36, SHADE, line) + `<circle r="10" fill="none" stroke="${INK}" stroke-width="3"/><text y="6" class="act-num" font-size="17">$</text>`;
const envelope = box(-58, -32, 116, 64, SHADE, line) + `<path d="M-58-32L0 8 58-32" fill="${PAPER}" ${line}/><circle cy="4" r="8" fill="${RED}" stroke="${INK}" stroke-width="3"/>`;
const coin = `<circle r="11" fill="${GOLD}" ${line}/><path d="M0-5v10" stroke="${INK}" stroke-width="3"/>`;
// A man in a hat, mid-stride. The legs are apart so they can swing.
const runner = (n, coat) => g(`leg${n}a`, `<path d="M0 0L-15 26l-9 2" fill="none" stroke="${INK}" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>`, '100% 0')
  + g(`leg${n}b`, `<path d="M0 0l16 20 0 12 7 0" fill="none" stroke="${INK}" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>`, '0 0')
  + `<path d="M-13-46Q-24-16-20 6L15 8Q17-22 13-44Q0-54-13-46z" fill="${coat}" ${line}/><path d="M8-34l21 11-5 11" fill="none" stroke="${INK}" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/>`
  + `<circle cx="5" cy="-58" r="11" fill="${SHADE}" ${line}/><path d="M-13-64h37" stroke="${INK}" stroke-width="6" stroke-linecap="round"/><path d="M-6-66l3-14h17l3 14z" fill="${INK}"/>`;
const flag = `<path d="M0 0v-64" stroke="${INK}" stroke-width="7" stroke-linecap="round"/><path d="M2-62q18-10 34 0t30 0v32q-16 8-30 0t-34 0z" fill="${RED}" ${line}/><path d="M34-54l3 7 8 1-6 5 2 8-7-4-7 4 2-8-6-5 8-1z" fill="${PAPER}"/>`;
const balloon = (fill, inner, flip) => `<path d="M-46-26h92v44h-${flip ? 20 : 58}l${flip ? '-2 16-18-16h-52' : '-18 16-2-16h-14'}z" fill="${fill}" ${line}/>${inner}`;

const SCENES = {
  Dice: () => bricks + dots + box(0, 132, 360, 70, SHADE) + box(0, 132, 360, 9, PAPER) + `<path d="M0 132h360M0 168h360" stroke="${INK}" stroke-width="4"/>`
    + at(178, 142, g('d1', face(5))) + at(246, 150, g('d2', face(2)))
    + at(84, 104, g('cup', `<path d="M-32-40h64l-8 74h-48z" fill="#5b2417" ${line}/><ellipse cy="-40" rx="32" ry="9" fill="${INK}"/><path d="M-29-16h58" stroke="${GOLD}" stroke-width="5"/>`))
    + at(212, 126, g('hit', burst(46, RED))) + at(212, 112, g('knife', knife, '50% 100%')),
  Collect: () => dots + box(0, 146, 360, 60, '#5b2417') + `<path d="M0 146h360" ${line}/><path d="M0 166h360M0 186h360" stroke="${INK}" stroke-width="2" opacity=".5"/>`
    + [0, 1, 2].map((i) => at(150 + i * 12, 70, g(`b${i}`, bill, '50% 100%'))).join('')
    + [0, 1, 2, 3, 4].map((i) => at(154 + (i % 2) * 14, 126 - i * 15, g(`e${i}`, envelope))).join('')
    + [0, 1, 2].map((i) => at(262 + i * 20, 150 - (i % 2) * 8, g(`c${i}`, coin))).join(''),
  Recruit: () => dots + g('card', `${box(76, 22, 208, 150, PAPER, line)}<g data-k="back">${box(88, 34, 184, 126, RED)}<path d="${Array.from({ length: 15 }, (_, i) => `M${88 + i * 13} 34l-0 126`).join('')}" stroke="${INK}" stroke-width="2" opacity=".45"/><circle cx="180" cy="97" r="26" fill="${PAPER}" ${line}/><text x="180" y="107" class="act-num" font-size="30">?</text></g><g data-k="front"></g>`)
    + at(134, 146, g('stamp', '')),
  LayLow: () => box(0, 0, 360, 200, '#8c7a5a') + box(36, 16, 214, 158, NIGHT)
    + `<path d="M36 120h22V84h26v24h30V70h34v50h26V92h30v26h46v56H36z" fill="${INK}"/><circle cx="214" cy="46" r="13" fill="${SHADE}"/>`
    + `<clipPath id="act-pane">${box(36, 16, 214, 158, INK)}</clipPath><g clip-path="url(#act-pane)">${at(70, 158, g('car', `<path d="M-34 0h72V-14l-14-3-10-14h-26l-8 14-14 4z" fill="${PAPER}" ${line}/><circle cx="-18" r="8" fill="${INK}"/><circle cx="22" r="8" fill="${INK}"/>${g('siren', box(-8, -40, 14, 9, RED, line))}`))}</g>`
    + [0, 1, 2, 3, 4, 5, 6, 7].map((i) => g(`s${i}`, box(38, 17 + i * 19.6, 210, 19.2, SHADE, `stroke="${INK}" stroke-width="2.5"`), '50% 0')).join('')
    + box(36, 16, 214, 158, 'none', `stroke="${INK}" stroke-width="8"`) + g('dim', box(0, 0, 360, 200, INK))
    + at(300, 0, `${box(-13, 22, 26, 118, PAPER, `rx="13" ${line}`)}${g('heat', box(-7, 30, 14, 108, RED), '50% 100%')}<circle cy="150" r="20" fill="${RED}" ${line}/>`),
  TakeCorner: (o) => bricks + dots + box(0, 164, 360, 40, SHADE) + `<path d="M0 164h360" ${line}/>`
    + box(262, 52, 9, 114, INK) + at(222, 42, g('sign', `${box(-112, -22, 224, 44, PAPER, `rx="4" ${line}`)}${box(-105, -15, 210, 30, 'none', `stroke="${INK}" stroke-width="1.5"`)}<text y="7" class="act-num" font-size="${Math.min(22, 330 / Math.max(8, o.name.length))}">${esc(o.name)}</text>`))
    + at(222, 42, g('cross', `<path d="M-92-20Q0 4 88 22M-84 24Q10-2 94-22" fill="none" stroke="${RED}" stroke-width="9" stroke-linecap="round"/>`))
    + at(292, 166, g('flag', flag, '0 100%'))
    + (o.approach === 'Force' ? [2, 1, 0].map((i) => at(92 - i * 34, 142 + (i % 2) * 5, g(`r${i}`, `<g transform="scale(.82)">${runner(i, ['#7a1812', '#57524a', RED][i])}</g>`))).join('') : '')
    + (o.approach === 'Pay' ? at(80, 116, g('pay', at(8, -14, bill) + envelope)) : '')
    + (o.approach === 'Talk' ? at(70, 104, g('t0', balloon(PAPER, [-20, 0, 20].map((x) => `<circle cx="${x}" cy="-4" r="5" fill="${INK}"/>`).join('')))) + at(184, 118, g('t1', balloon(SHADE, `<path d="M-28-10h56M-28 4h36" stroke="${INK}" stroke-width="5"/>`, true))) : '')
    + at(196, 116, g('hit', burst(40, RED))),
};

// ── Playing ──
function el(k) {
  return live?.root.querySelector(`[data-k="${k}"]`);
}
function run(k, frames, d, delay = 0, easing = out, more = {}) {
  const e = typeof k === 'string' ? el(k) : k;
  e?.animate(frames, { duration: still.matches ? 1 : d, delay: still.matches ? 0 : delay, easing, fill: 'both', ...more });
}
const t = (x, y, r = 0, s = 1) => ({ transform: `translate(${x}px,${y}px) rotate(${r}deg) scale(${s})` });
const hide = (...ks) => ks.forEach((k) => el(k) && (el(k).style.opacity = 0));
const show = (...ks) => ks.forEach((k) => el(k) && (el(k).style.opacity = 1));
function loop(k, frames, d, delay = 0) {
  if (!still.matches) live.loops.push(el(k)?.animate(frames, { duration: d, delay, iterations: Infinity, easing: 'ease-in-out' }));
}
function shake(e, d = 340) {
  e?.animate([0, -7, 6, -5, 3, 0].map((x) => ({ transform: `translateX(${x}px)` })), { duration: still.matches ? 1 : d, composite: 'add' });
}

// What the wait looks like, then how each ending plays.
const PLAY = {
  Dice: {
    wait() {
      hide('d1', 'd2', 'hit', 'knife');
      loop('cup', [t(0, 0, -7), t(5, -6, 9), t(-3, 2, -10), t(4, -3, 6), t(0, 0, -7)], 330);
    },
    end(o) {
      // Winning throws are naturals, losing ones craps: the dice never argue with the money.
      const [a, b] = o.good ? [[3, 4], [5, 2], [6, 1], [5, 6]][Math.abs(o.cash) % 4] : [[1, 1], [1, 2]][Math.abs(o.cash) % 2];
      run('cup', [t(0, 0, 0), t(14, -18, 74)], 260);
      [['d1', a, -86, 0], ['d2', b, -150, 60]].forEach(([k, n, x, w]) => {
        const e = el(k);
        show(k);
        e.innerHTML = face(n);
        run(k, [
          { ...t(x, -52, -60, 0.7), offset: 0 }, { ...t(x * 0.45, 0, 250), offset: 0.36, easing: 'ease-out' },
          { ...t(x * 0.2, -34, 400), offset: 0.58, easing: 'ease-in' }, { ...t(0, 0, 540), offset: 0.8 },
          { ...t(4, -7, 548), offset: 0.9 }, { ...t(0, 0, k === 'd1' ? 532 : 551), offset: 1 },
        ], 620, w, 'linear');
      });
      if (!o.knife) return;
      show('knife');
      if (o.good) {
        // It comes down, and gets knocked out of the frame.
        show('hit');
        run('hit', [{ ...t(0, -40, 0, 0), opacity: 1 }, { ...t(0, -40, 20, 1), opacity: 1, offset: 0.35 }, { ...t(0, -40, 30, 1.15), opacity: 0 }], 420, 860);
        run('knife', [{ ...t(60, -150, 30), offset: 0 }, { ...t(6, -34, 8), offset: 0.38, easing: 'ease-out' }, { ...t(230, -150, 760), offset: 1 }], 760, 700, 'ease-in');
      } else {
        run('knife', [{ ...t(40, -190, 24), offset: 0 }, { ...t(0, 0, 4), offset: 0.5 }, { ...t(0, 0, -7), offset: 0.64 }, { ...t(0, 0, 6), offset: 0.78 }, { ...t(0, 0, 2), offset: 1 }], 460, 660, 'ease-in');
        setTimeout(() => shake(live?.panel), still.matches ? 0 : 890);
      }
    },
  },
  Collect: {
    wait() {
      hide('e1', 'e2', 'e3', 'e4', 'b0', 'b1', 'b2', 'c0', 'c1', 'c2');
      run('e0', [{ ...t(-260, 10, -20) }, { ...t(0, 0, -4) }], 340, 0, snap);
      loop('e0', [t(0, 0, -4), t(0, -7, 2), t(0, 0, -4)], 420, 340);
    },
    end(o) {
      const n = Math.min(5, Math.max(1, o.corners));
      run('e0', [t(0, 0, -4), t(0, 0, -4)], 1);
      for (let i = 1; i < n; i++) {
        show(`e${i}`);
        run(`e${i}`, [t(i % 2 ? 260 : -260, -70, i % 2 ? 40 : -40), t(0, 0, [-4, 5, -3, 6, -2][i])], 300, i * 95, snap);
      }
      const top = n * 95 + 150, lift = (n - 1) * 15;
      for (let i = 0; i < 3; i++) {
        show(`b${i}`, `c${i}`);
        run(`b${i}`, [{ ...t(0, 60 - lift, 0, 0.5), opacity: 0 }, { ...t((i - 1) * 32, 14 - lift, (i - 1) * 24), opacity: 1 }], 320, top + i * 60, snap);
        run(`c${i}`, [t(-30, -170, -200), { ...t(0, 0, 0), offset: 0.7 }, { ...t(2, -12, 40), offset: 0.85 }, t(0, 0, 0)], 460, top + 40 + i * 90, 'ease-in');
      }
    },
  },
  Recruit: {
    wait() {
      hide('front', 'stamp');
      run('card', [t(0, 220, 14), t(0, 0, -3)], 300, 0, snap);
      loop('card', [t(0, 0, -3), t(0, -5, 2), t(0, 0, -3)], 460, 300);
    },
    end(o) {
      const h = [...o.name].reduce((a, c) => a + c.charCodeAt(0), 0);
      // No portrait: a shape in the light, with a hat, a bun or short hair.
      const who = o.face ? `<image href="${esc(o.face)}" x="88" y="40" width="82" height="112" preserveAspectRatio="xMidYMin slice"/>`
        : `<path d="M94 152q2-34 24-38v-10h22v10q22 4 24 38z" fill="${['#5b2417', '#3d3a35', '#7a1812'][h % 3]}" ${line}/><ellipse cx="129" cy="86" rx="17" ry="21" fill="${INK}"/>`
          + [`<path d="M100 78h58" stroke="${INK}" stroke-width="8" stroke-linecap="round"/><path d="M111 76l4-18h28l4 18z" fill="${INK}"/><path d="M112 73h34" stroke="${RED}" stroke-width="4"/>`, `<circle cx="129" cy="60" r="11" fill="${INK}"/>`, ''][h % 3];
      const words = o.name.split(' ');
      el('front').innerHTML = box(88, 38, 82, 114, '#cdbf9c') + `<path d="M88 60h82M88 84h82M88 108h82M88 132h82" stroke="${INK}" stroke-width="1" opacity=".35"/>${who}${box(88, 38, 82, 114, 'none', line)}`
        + words.map((w, i) => `<text x="180" y="${64 + i * 25}" class="act-name" font-size="${Math.min(25, 170 / w.length)}">${esc(w)}</text>`).join('')
        + `<path d="M180 ${74 + (words.length - 1) * 25}h92" stroke="${INK}" stroke-width="2"/><text x="180" y="${94 + (words.length - 1) * 25}" class="act-label" font-size="13">${esc(o.trait)}</text>`;
      run('card', [{ transform: 'rotate(-3deg) scale(1,1)' }, { transform: 'rotate(2deg) scale(.02,1.08)' }], 150, 0, 'ease-in');
      const turn = () => {
        if (!live) return;
        hide('back'); show('front');
        run('card', [{ transform: 'rotate(2deg) scale(.02,1.2)' }, { transform: 'rotate(4deg) scale(1.16,1.16)', offset: 0.6 }, { transform: 'rotate(-2deg) scale(1,1)' }], 320, 0, 'ease-out');
      };
      still.matches ? turn() : setTimeout(turn, 150);
      el('stamp').innerHTML = `${box(-44, -17, 88, 34, 'none', `rx="3" stroke="${RED}" stroke-width="5"`)}<text y="7" class="act-label" text-anchor="middle" font-size="${Math.min(19, 116 / o.stamp.length)}" fill="${RED}" style="fill:${RED};text-anchor:middle">${esc(o.stamp)}</text>`;
      show('stamp');
      run('stamp', [{ ...t(0, 0, -30, 3), opacity: 0 }, { ...t(0, 0, -11, 0.94), opacity: 1, offset: 0.7 }, { ...t(0, 0, -11, 1), opacity: 1 }], 240, 640, fall);
    },
  },
  LayLow: {
    wait(o) {
      hide('dim');
      for (let i = 0; i < 8; i++) run(`s${i}`, [{ transform: 'scaleY(.16)' }, { transform: `scaleY(${i < 2 ? 1 : 0.16})` }], 220, i * 30);
      run('heat', [{ transform: `scaleY(${o.heat / 100})` }, { transform: `scaleY(${o.heat / 100})` }], 1);
      loop('siren', [{ opacity: 1 }, { opacity: 0.15 }, { opacity: 1 }], 380);
      loop('car', [t(0, 0), t(14, 0), t(0, 0)], 1500);
    },
    end(o) {
      run('car', [t(0, 0), t(250, 0)], 760, 0, 'ease-in');
      for (let i = 0; i < 8; i++) run(`s${i}`, [{ transform: `scaleY(${i < 2 ? 1 : 0.16})` }, { transform: 'scaleY(1.06)', offset: 0.7 }, { transform: 'scaleY(1)' }], 200, 260 + i * 65);
      show('dim');
      run('dim', [{ opacity: 0 }, { opacity: 0.42 }], 380, 700);
      run('heat', [{ transform: `scaleY(${o.was / 100})` }, { transform: `scaleY(${o.heat / 100})` }], 700, 420, 'ease-in-out');
    },
  },
  TakeCorner: {
    wait(o) {
      hide('hit', 'flag', 'cross');
      run('sign', [{ ...t(0, -80, -4) }, { ...t(0, 0, 0) }], 300, 0, snap);
      if (o.approach === 'Force') {
        for (let i = 0; i < 3; i++) {
          run(`r${i}`, [t(-190, 0), t(0, 0)], 300, i * 50);
          loop(`r${i}`, [t(0, 0), t(3, -6, 3), t(0, 0)], 300, 300 + i * 50);
        }
      } else if (o.approach === 'Pay') {
        run('pay', [t(-200, 0, -30), t(0, 0, -5)], 300, 0, snap);
        loop('pay', [t(0, 0, -5), t(8, -5, 3), t(0, 0, -5)], 460, 300);
      } else {
        hide('t1');
        run('t0', [t(0, 20, -8, 0), t(0, 0, 0, 1)], 260, 0, snap);
        loop('t0', [t(0, 0), t(0, -5), t(0, 0)], 520, 260);
      }
    },
    end(o) {
      const land = o.approach === 'Force' ? 520 : 460;
      if (o.approach === 'Force') {
        for (let i = 0; i < 3; i++) {
          [['a', 34, -40], ['b', -38, 34]].forEach(([l, x, y]) => run(`leg${i}${l}`, [{ transform: `rotate(${x}deg)` }, { transform: `rotate(${y}deg)` }], 95, 0, 'ease-in-out', { iterations: still.matches ? 1 : 8, direction: 'alternate' }));
          run(`r${i}`, o.good ? [t(0, 0), t([150, 146, 150][i], 0, 6)] : [t(0, 0), { ...t(74, 0, 8), offset: 0.42 }, { ...t(-40, -46, -110), offset: 0.7 }, t(-230 + i * 20, 8, -200)], o.good ? 520 : 820, i * 40, o.good ? 'ease-in-out' : 'linear');
        }
      } else if (o.approach === 'Pay') {
        run('pay', o.good ? [t(0, 0, -5), t(128, -26, 10, 0.8)] : [t(0, 0, -5), { ...t(80, -10, 6), offset: 0.4 }, t(-230, 50, -60)], o.good ? 440 : 760, 0, 'ease-in-out');
      } else {
        show('t1');
        run('t1', [t(0, 20, 8, 0), t(0, 0, 0, 1)], 240, 60, snap);
        if (!o.good) el('t1').innerHTML = balloon(RED, `<path d="M-14-18L14 10M14-18L-14 10" stroke="${PAPER}" stroke-width="8" stroke-linecap="round"/>`, true);
        if (!o.good) run('t0', [t(0, 0), t(-30, 60, -24, 0.7)], 420, 460, 'ease-in');
      }
      if (o.good) {
        show('flag');
        run('flag', [t(0, -150, 24), { ...t(0, 5, -3), offset: 0.6 }, { ...t(0, 0, 6), offset: 0.8 }, t(0, 0, 0)], 420, land, 'ease-in');
        run('sign', [t(0, 0), { ...t(0, 9, 3), offset: 0.35 }, { ...t(0, -3, -2), offset: 0.7 }, t(0, 0)], 340, land + 240);
      } else {
        show('hit');
        run('hit', [t(0, 0, -20, 0), { ...t(0, 0, 10, 1.1), offset: 0.3 }, { ...t(0, 0, 14, 1), offset: 0.7 }, { ...t(0, 0, 14, 0.9), opacity: 0 }], 620, 330);
        show('cross');
        run('cross', [{ ...t(0, 0, 0, 1.6), opacity: 0 }, { ...t(0, 6, -5), opacity: 1 }], 200, 760, fall);
        run('sign', [t(0, 0), { ...t(-6, 3, -4), offset: 0.3 }, { ...t(5, 0, 3), offset: 0.6 }, t(0, 6, -5)], 460, 360);
        setTimeout(() => shake(live?.panel), still.matches ? 0 : 350);
      }
    },
  },
};

// ── The energy that is spent ──
const seen = (e) => {
  const r = e.getBoundingClientRect();
  return r.width > 0 && r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth
    && e.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2));
};
function spend(root, panel, cost, button) {
  if (still.matches) return;
  let from = [...document.querySelectorAll('.file .pips i.on')].filter(seen).slice(-cost);
  if (!from.length) from = [...document.querySelectorAll('.res-energy dt i')].filter(seen);
  if (!from.length && button) from = [...button.querySelectorAll('.cost i')];
  if (!from.length) return;
  const p = panel.getBoundingClientRect(), x = p.left + p.width / 2, y = p.top + p.height / 2;
  for (let i = 0; i < cost; i++) {
    const src = from[i % from.length], r = src.getBoundingClientRect(), e = document.createElement('i');
    const dx = r.left + r.width / 2, dy = r.top + r.height / 2;
    e.className = 'act-pip';
    root.append(e);
    e.animate([
      { transform: `translate(${dx}px,${dy}px) scale(1)`, opacity: 1 },
      { transform: `translate(${dx + (x - dx) * 0.25}px,${dy + (y - dy) * 0.25 - 26}px) scale(1.9) rotate(140deg)`, opacity: 1, offset: 0.4 },
      { transform: `translate(${x}px,${y}px) scale(.6) rotate(420deg)`, opacity: 0.9 },
    ], { duration: 460, delay: i * 90, easing: 'ease-in', fill: 'both' });
    src.animate([{ opacity: 1 }, { opacity: 0.1 }, { opacity: 0.1 }], { duration: 700, delay: i * 90 });
  }
}

function drop() {
  if (!live) return;
  if (live.o.act === 'Dice') cue('shake', { on: false });
  live.timers.forEach(clearTimeout);
  cancelAnimationFrame(live.frame);
  live.root.remove();
  live = null;
}

// The number on the red tag counts up to what the Ledger says.
function tally(from, to, print) {
  const tag = live.root.querySelector('.act-tally');
  tag.textContent = print(still.matches ? to : from);
  run(tag, [{ transform: 'rotate(-14deg) scale(0)' }, { transform: 'rotate(-5deg) scale(1)' }], 260, 560, snap);
  if (still.matches || from === to) return;
  const t0 = performance.now() + 620, me = live;
  const step = (now) => {
    if (live !== me) return;
    const p = Math.min(1, Math.max(0, (now - t0) / 420));
    tag.textContent = print(Math.round(from + (to - from) * (1 - (1 - p) ** 2)));
    if (p < 1) me.frame = requestAnimationFrame(step);
  };
  me.frame = requestAnimationFrame(step);
}

export function actStart(json, quiet = false) {
  drop();
  const o = JSON.parse(json), home = document.querySelector('.game');
  if (!home || !SCENES[o.act] || document.hidden) return;
  const root = document.createElement('div');
  root.className = `act act-${o.act.toLowerCase()}`;
  root.setAttribute('aria-hidden', 'true');
  root.innerHTML = `<div class="act-panel"><svg viewBox="0 0 360 200"><defs><pattern id="act-dots" width="13" height="13" patternUnits="userSpaceOnUse" patternTransform="rotate(30)"><circle cx="6" cy="6" r="4" fill="${RED}"/></pattern></defs>${SCENES[o.act](o)}</svg><b class="act-tally"></b></div>`;
  home.append(root);
  live = { root, panel: root.firstChild, o, quiet, at: performance.now(), loops: [], timers: [], button: document.activeElement?.closest?.('button') };
  if (still.matches) root.classList.add('waiting');
  else live.panel.animate([{ transform: 'rotate(-7deg) scale(.5)', opacity: 0 }, { transform: 'rotate(-1.5deg) scale(1)', opacity: 1 }], { duration: 260, easing: snap });
  PLAY[o.act].wait(o);
  if (!quiet) { cue('spend'); if (o.act === 'Dice') cue('shake', { on: true }); }
  spend(root, live.panel, o.cost, live.button);
}

export function actEnd(json) {
  if (!live) return;
  const me = live, res = json && JSON.parse(json);
  const finish = () => {
    if (live !== me) return;
    if (!res) {
      // Refused after all: the panel shakes its head and leaves.
      shake(me.panel);
      shake(me.button);
      me.timers.push(setTimeout(leave, 360));
      return;
    }
    me.root.classList.remove('waiting');
    me.loops.forEach((a) => a?.cancel());
    const o = { ...me.o, ...res };
    me.root.classList.add(!o.good ? 'bad' : o.cash > 0 ? 'good' : 'paid');
    PLAY[o.act].end(o);
    // What is won is heard when it reaches the counter; a game that was played has said the rest.
    if (!me.quiet) {
      if (o.act === 'Dice') { cue('shake', { on: false }); cue('throw'); }
      if (!o.good) me.timers.push(setTimeout(() => cue('bad'), 420));
    }
    const money = (n) => {
      const d = Math.abs(n).toLocaleString(o.lang), sign = n < 0 ? '\u2212' : '+';
      return o.lang === 'fr' ? `${sign}${d}\u00a0$` : `${sign}$${d}`;
    };
    if (o.act === 'LayLow') tally(o.was, o.heat, (n) => `${o.label} ${n}`);
    else if (o.cash || o.act === 'Dice') tally(0, o.cash, money);
    me.timers.push(setTimeout(leave, SHOW + (o.knife ? 250 : 0)));
  };
  const leave = () => {
    if (live !== me) return;
    if (still.matches) return drop();
    me.panel.animate([{ transform: 'rotate(-1.5deg) scale(1)', opacity: 1 }, { transform: 'translateY(-26px) rotate(3deg) scale(.94)', opacity: 0 }], { duration: 170, easing: 'ease-in', fill: 'both' });
    me.timers.push(setTimeout(() => live === me && drop(), 170));
  };
  me.timers.push(setTimeout(finish, Math.max(0, WAIT - (performance.now() - me.at))));
}

// The result alone, with no wait before it: one call for a game that has just ended, or for "Auto".
// `opening` is what actStart takes, `result` what actEnd takes.
export function actResult(opening, result) {
  actStart(opening, true);
  if (live) live.at -= WAIT;
  actEnd(result);
}

if (typeof window !== 'undefined') {
  // Any tap or key ends the scene, and goes on to whatever it was meant for.
  addEventListener('pointerdown', (e) => {
    drop();
    // A closed action says no. Disabled buttons send no click, so look at what is under the finger.
    const b = document.elementFromPoint(e.clientX, e.clientY)?.closest?.('.actions button:disabled');
    if (b) {
      shake(b);
      shake([...document.querySelectorAll('.res-energy, .file .hustle')].find(seen));
    }
  }, true);
  addEventListener('keydown', drop, true);
}
