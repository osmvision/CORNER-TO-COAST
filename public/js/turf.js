// Gang turf painted in map space: land belongs to the strongest city near it, else to its state.

export const MAP_W = 975;
export const MAP_H = 610;
const SCALE = 1.5;
const REACH = 118;
const ISLANDS = new Set(['AK', 'HI']);

function rgb(hex) {
  const n = parseInt(hex.replace('#', ''), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const scale = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
const WHITE = [255, 255, 255];

const LINE = [20, 17, 14];

function hatched(kind, x, y) {
  switch (kind) {
    case 'Lines': return ((x + y) % 7) < 1.4;
    case 'Cross': return ((x + y) % 7) < 1.2 || ((x - y + 700) % 7) < 1.2;
    case 'Dots': {
      const dx = (x % 7) - 3.5;
      const dy = (y % 7) - 3.5;
      return dx * dx + dy * dy < 2.2;
    }
    default: return false;
  }
}

const wobble = (x, y) =>
  Math.sin(x * 0.071 + Math.sin(y * 0.053) * 2.1) * 5 + Math.sin(y * 0.093 + x * 0.031) * 4;

/** states: [{abbr, d}], cities: [{x, y, income}]. Works out once which city or state holds each pixel. */
export function makeTurf(states, cities) {
  const W = Math.round(MAP_W * SCALE);
  const H = Math.round(MAP_H * SCALE);

  const ids = document.createElement('canvas');
  ids.width = W; ids.height = H;
  const ig = ids.getContext('2d', { willReadFrequently: true });
  ig.scale(SCALE, SCALE);
  states.forEach((s, i) => {
    ig.fillStyle = `rgb(${i + 1},0,0)`;
    ig.fill(new Path2D(s.d));
  });
  const idData = ig.getImageData(0, 0, W, H).data;

  const weights = cities.map((c) => {
    const w = 0.75 + Math.min(c.income, 4800) / 4800 * 0.6;
    return 1 / (w * w);
  });
  const state = new Int16Array(W * H).fill(-1);
  const cell = new Int16Array(W * H).fill(-1);
  const reach = REACH * REACH;
  for (let py = 0; py < H; py++) {
    for (let px = 0; px < W; px++) {
      const i = py * W + px;
      if (idData[i * 4 + 3] < 128) continue;
      state[i] = idData[i * 4] - 1;
      if (ISLANDS.has(states[state[i]]?.abbr)) continue;
      const x = px / SCALE;
      const y = py / SCALE;
      const wx = x + wobble(x, y);
      const wy = y + wobble(y + 300, x);
      let best = -1;
      let bestD = reach;
      for (let c = 0; c < cities.length; c++) {
        const dx = wx - cities[c].x;
        const dy = wy - cities[c].y;
        const d = (dx * dx + dy * dy) * weights[c];
        if (d < bestD) { bestD = d; best = c; }
      }
      cell[i] = best;
    }
  }

  /** cityOwners and stateOwners: [{owner, ink, pattern}], the state ones for land no city reaches. */
  function paint(cityOwners, stateOwners) {
    const powers = new Map();
    const look = (o) => {
      if (!o) return null;
      if (!powers.has(o.owner)) powers.set(o.owner, powers.size);
      return { id: powers.get(o.owner), fill: rgb(o.ink), pattern: o.pattern };
    };
    const cl = cityOwners.map(look);
    const sl = stateOwners.map(look);
    const key = new Int16Array(W * H).fill(-1);
    for (let i = 0; i < key.length; i++) {
      const src = cell[i] >= 0 ? cl[cell[i]] : state[i] >= 0 ? sl[state[i]] : null;
      if (src) key[i] = src.id;
    }
    const n = key.length;
    const differs = (k, j) => j >= 0 && j < n && key[j] !== -1 && key[j] !== k;
    const sea = (j) => j >= 0 && j < n && state[j] < 0;

    const out = document.createElement('canvas');
    out.width = W; out.height = H;
    const og = out.getContext('2d');
    const img = og.createImageData(W, H);
    const px = img.data;
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const i = y * W + x;
        const right = x + 1 < W;
        const left = x > 0;
        let c;
        const st = state[i];
        if (st < 0) {
          c = LINE;
        } else {
          const loose = cell[i] < 0;
          const src = loose ? sl[st] : cl[cell[i]];
          if (!src) continue;
          const k = key[i];
          c = src.fill;
          if (hatched(src.pattern, x / SCALE, y / SCALE)) c = mix(c, WHITE, 0.2);
          if (loose) c = scale(c, 0.5);
          if ((right && state[i + 1] >= 0 && state[i + 1] !== st) ||
            (i + W < n && state[i + W] >= 0 && state[i + W] !== st)) c = mix(c, LINE, 0.3);
          if ((right && differs(k, i + 1)) || differs(k, i + W) || (left && differs(k, i - 1)) || differs(k, i - W)) {
            c = LINE;
          }
          if ((right && sea(i + 1)) || (left && sea(i - 1)) || sea(i + W) || sea(i - W)) c = LINE;
        }
        px[i * 4] = c[0];
        px[i * 4 + 1] = c[1];
        px[i * 4 + 2] = c[2];
        px[i * 4 + 3] = 255;
      }
    }
    og.putImageData(img, 0, 0);
    return out;
  }

  return { W, H, paint };
}
