// The payoff you can see: chips and bills fly to where the money goes, a number counts up, ink stars
// burst. Three sizes. Never blocks a tap, never lasts two seconds, and does nothing at all when the
// player asked for less motion: whatever it celebrates is already written on the screen.

const SIZE = {
  small: { chips: 7, stars: 3, life: 850, reach: 90, flash: 0, px: 34 },
  good: { chips: 16, stars: 7, life: 1250, reach: 150, flash: 0.16, px: 46 },
  huge: { chips: 38, stars: 13, life: 1750, reach: 230, flash: 0.26, px: 62 },
};
const INK = '#121110', PAPER = '#f6f1e3', RED = '#c8201a', GOLD = '#e0a92e', GREEN = '#9db183';
const RANK = { small: 0, good: 1, huge: 2 };
let live = null;

export const stop = () => { live?.done(); };

/** The middle of an element, of the first visible match of a selector, or a point as it is. */
function centre(x) {
  if (!x) return null;
  if (typeof x.x === 'number' && !x.getBoundingClientRect) return x;
  const el = typeof x === 'string' ? [...document.querySelectorAll(x)].find((e) => e.getClientRects().length) : x;
  const r = el?.getBoundingClientRect();
  return r && r.width ? { x: r.left + r.width / 2, y: r.top + r.height / 2 } : null;
}
const ease = (p) => 1 - (1 - p) ** 3;

function star(g, r, fill) {
  g.beginPath();
  for (let i = 0; i < 16; i++) {
    const a = (i / 16) * Math.PI * 2, d = i % 2 ? r * 0.45 : r;
    g[i ? 'lineTo' : 'moveTo'](Math.cos(a) * d, Math.sin(a) * d);
  }
  g.closePath();
  g.fillStyle = fill; g.fill();
  g.lineWidth = 2.5; g.strokeStyle = INK; g.stroke();
}

function chip(g, r, color, squash) {
  g.scale(1, squash);
  g.beginPath(); g.arc(0, 0, r, 0, 7);
  g.fillStyle = color; g.fill();
  g.lineWidth = 2.5; g.strokeStyle = INK; g.stroke();
  g.strokeStyle = PAPER; g.lineWidth = r * 0.32;
  g.setLineDash([r * 0.5, r * 0.62]);
  g.beginPath(); g.arc(0, 0, r * 0.74, 0, 7); g.stroke();
  g.setLineDash([]);
}

function bill(g, r) {
  g.fillStyle = GREEN; g.fillRect(-r * 1.6, -r * 0.8, r * 3.2, r * 1.6);
  g.lineWidth = 2.5; g.strokeStyle = INK; g.strokeRect(-r * 1.6, -r * 0.8, r * 3.2, r * 1.6);
  g.fillStyle = PAPER; g.beginPath(); g.arc(0, 0, r * 0.45, 0, 7); g.fill();
}

/**
 * One burst. `from` and `to`: an element, a selector or a point; without `to`, the chips fall.
 * `amount`: a number to count up to, written by `print`. `host`: where to draw, the page by default.
 */
export function burst({
  size = 'small', from, to, amount = 0, host = document.body,
  print = (n) => `+$${n.toLocaleString('en-US')}`,
  still = matchMedia('(prefers-reduced-motion: reduce)').matches,
} = {}) {
  if (still || document.hidden) return;
  // A big one is not cut short by a small one.
  if (live?.cv.isConnected && RANK[size] < live.rank) return;
  stop();
  const S = SIZE[size] || SIZE.small, W = innerWidth, H = innerHeight, k = Math.min(2, devicePixelRatio || 1);
  const a = centre(from) || { x: W / 2, y: H * 0.42 }, b = centre(to);
  const cv = document.createElement('canvas');
  cv.className = 'juice';
  cv.setAttribute('aria-hidden', 'true');
  cv.width = W * k; cv.height = H * k;
  cv.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:9000';
  host.append(cv);
  const g = cv.getContext('2d'), R = Math.random, reach = Math.min(S.reach, W * 0.42);
  const bits = Array.from({ length: S.chips }, (_, i) => {
    const t = R() * Math.PI * 2, d = reach * (0.35 + R() * 0.65);
    return {
      x: Math.cos(t) * d, y: Math.sin(t) * d * 0.8 - reach * 0.25, r: 8 + R() * 5, spin: (R() - 0.5) * 9,
      note: i % 3 === 1, color: [RED, INK, GOLD][i % 3], late: (i / S.chips) * 0.28,
    };
  });
  const stars = Array.from({ length: S.stars }, (_, i) => {
    const t = (i / S.stars) * Math.PI * 2 + R() * 0.5;
    return { x: Math.cos(t), y: Math.sin(t), d: reach * (0.75 + R() * 0.55), r: 9 + R() * 12, fill: i % 2 ? GOLD : RED, turn: R() * 3 };
  });
  const t0 = performance.now();
  let raf = 0;
  const me = { cv, rank: RANK[size] ?? 0, done() { cancelAnimationFrame(raf); cv.remove(); if (live === me) live = null; } };
  live = me;

  const frame = (now) => {
    const p = Math.max(0, (now - t0) / S.life);
    if (p >= 1) return me.done();
    raf = requestAnimationFrame(frame);
    g.setTransform(k, 0, 0, k, 0, 0);
    g.clearRect(0, 0, W, H);
    // One soft flash of gold and red, gone in a third of the time.
    if (S.flash && p < 0.35) {
      const f = g.createRadialGradient(a.x, a.y, 0, a.x, a.y, Math.max(W, H) * 0.7), v = S.flash * (1 - p / 0.35);
      f.addColorStop(0, `rgba(224,169,46,${v})`);
      f.addColorStop(0.55, `rgba(200,32,26,${v * 0.6})`);
      f.addColorStop(1, 'rgba(200,32,26,0)');
      g.fillStyle = f; g.fillRect(0, 0, W, H);
    }
    if (p < 0.6) for (const s of stars) {
      const q = p / 0.6, z = 1 - q * q;
      g.save();
      g.translate(a.x + s.x * s.d * ease(q), a.y + s.y * s.d * ease(q));
      g.rotate(s.turn + q); g.scale(z, z);
      star(g, s.r, s.fill);
      g.restore();
    }
    for (const c of bits) {
      const q = p - c.late, home = Math.max(0, (q - 0.27) / 0.4);
      if (q <= 0 || home >= 1) continue;
      const out = ease(Math.min(1, q / 0.3)), h = home * home, grow = Math.min(1, q * 12);
      let x = a.x + c.x * out, y = a.y + c.y * out;
      if (b) { x += (b.x - x) * h; y += (b.y - y) * h; } else y += h * H * 0.6;
      const z = grow * (1 - h * (b ? 0.45 : 0.2));
      g.save();
      g.translate(x, y); g.rotate(c.spin * q); g.scale(z, z);
      if (c.note) bill(g, c.r); else chip(g, c.r, c.color, 0.45 + 0.55 * Math.abs(Math.cos(c.spin * q * 2)));
      g.restore();
    }
    if (amount) {
      const q = Math.min(1, p / 0.55), text = print(Math.round(amount * ease(q)));
      const px = Math.min(W * 0.15, S.px), z = Math.min(1, p * 12) * (q < 1 ? 1 + 0.12 * Math.sin(q * 26) * (1 - q) : 1);
      g.save();
      g.font = `italic 900 ${px}px Georgia,serif`;
      g.textAlign = 'center'; g.textBaseline = 'middle';
      const w = g.measureText(text).width + px * 0.7, h = px * 1.36, edge = w / 2 + 14;
      g.translate(Math.min(W - edge, Math.max(edge, a.x)), Math.max(h, a.y - reach * 0.2));
      g.rotate(-0.06); g.scale(z, z);
      g.globalAlpha = p > 0.85 ? (1 - p) / 0.15 : 1;
      g.fillStyle = INK; g.fillRect(-w / 2 + 6, -h / 2 + 6, w, h);
      g.fillStyle = RED; g.fillRect(-w / 2, -h / 2, w, h);
      g.lineWidth = 3; g.strokeStyle = INK; g.strokeRect(-w / 2, -h / 2, w, h);
      g.fillStyle = PAPER; g.fillText(text, 0, px * 0.04);
      g.restore();
    }
  };
  raf = requestAnimationFrame(frame);
}
