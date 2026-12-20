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
const FRONT = [214, 34, 26];
const FRONT_DARK = [120, 16, 12];
// Neighbours within two pixels: borders between gangs are drawn two pixels wide on each side.
const NEAR = [[1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2]];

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

  // The relief under the colours (public/atlas/us-relief.webp, same pixels as this canvas):
  // red is the hillshade, green the elevation.
  let relief = null;
  function setRelief(data) {
    relief = data && data.length === W * H * 4 ? data : null;
  }

  /**
   * cityOwners and stateOwners: [{owner, ink, pattern, name}], the state ones for land no city reaches.
   * fronts: [[powerA, powerB]], gangs at war: the border between them is drawn as a front line.
   */
  function paint(cityOwners, stateOwners, fronts = []) {
    const powers = new Map();
    const names = new Map();
    const look = (o) => {
      if (!o) return null;
      if (!powers.has(o.owner)) powers.set(o.owner, powers.size);
      if (o.name) names.set(powers.get(o.owner), o.name);
      return { id: powers.get(o.owner), fill: rgb(o.ink), pattern: o.pattern };
    };
    const cl = cityOwners.map(look);
    const sl = stateOwners.map(look);
    const key = new Int16Array(W * H).fill(-1);
    for (let i = 0; i < key.length; i++) {
      const src = cell[i] >= 0 ? cl[cell[i]] : state[i] >= 0 ? sl[state[i]] : null;
      if (src) key[i] = src.id;
    }
    const war = new Set();
    for (const [a, b] of fronts) {
      if (!powers.has(a) || !powers.has(b) || a === b) continue;
      war.add(powers.get(a) * 1000 + powers.get(b));
      war.add(powers.get(b) * 1000 + powers.get(a));
    }
    const n = key.length;
    const sea = (j) => j >= 0 && j < n && state[j] < 0;
    // 0: inside, 1: a gang border, 2: a front line.
    const edge = (k, x, y) => {
      let found = 0;
      for (const [dx, dy] of NEAR) {
        const xx = x + dx;
        const yy = y + dy;
        if (xx < 0 || yy < 0 || xx >= W || yy >= H) continue;
        const o = key[yy * W + xx];
        if (o === -1 || o === k) continue;
        if (war.has(k * 1000 + o)) return 2;
        found = 1;
      }
      return found;
    };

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
          if (hatched(src.pattern, x / SCALE, y / SCALE)) c = mix(c, WHITE, 0.1);
          if (loose) c = scale(c, 0.72);
          if (relief) {
            // Lit slopes and shadowed valleys under the gang's colour; high ground a touch paler.
            c = scale(c, 0.52 + 0.48 * (relief[i * 4] / 128));
            c = mix(c, WHITE, (relief[i * 4 + 1] / 255) * 0.1);
          }
          if ((right && state[i + 1] >= 0 && state[i + 1] !== st) ||
            (i + W < n && state[i + W] >= 0 && state[i + W] !== st)) c = mix(c, LINE, 0.35);
          const e = edge(k, x, y);
          if (e === 2) c = ((x + y) >> 2) % 2 ? FRONT : FRONT_DARK;
          else if (e === 1) c = LINE;
          if ((right && sea(i + 1)) || (left && sea(i - 1)) || sea(i + W) || sea(i - W)) c = LINE;
        }
        px[i * 4] = Math.min(255, c[0]);
        px[i * 4 + 1] = Math.min(255, c[1]);
        px[i * 4 + 2] = Math.min(255, c[2]);
        px[i * 4 + 3] = 255;
      }
    }
    og.putImageData(img, 0, 0);
    writeNames(og, key, names);
    return out;
  }

  /** Each gang's name stretched across each sizeable stretch of its land, along its long side. */
  function writeNames(g, key, names) {
    const F = 3;
    const gw = Math.ceil(W / F);
    const gh = Math.ceil(H / F);
    const at = (gx, gy) => key[Math.min(H - 1, gy * F) * W + Math.min(W - 1, gx * F)];
    const seen = new Uint8Array(gw * gh);
    const queue = new Int32Array(gw * gh);
    for (let start = 0; start < gw * gh; start++) {
      if (seen[start]) continue;
      const k = at(start % gw, Math.floor(start / gw));
      seen[start] = 1;
      if (k < 0 || !names.has(k)) continue;
      // Flood the stretch of land this gang holds.
      let head = 0;
      let tail = 0;
      queue[tail++] = start;
      let sx = 0, sy = 0, sxx = 0, syy = 0, sxy = 0;
      while (head < tail) {
        const q = queue[head++];
        const qx = q % gw;
        const qy = (q - qx) / gw;
        sx += qx; sy += qy; sxx += qx * qx; syy += qy * qy; sxy += qx * qy;
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const nx = qx + dx;
          const ny = qy + dy;
          if (nx < 0 || ny < 0 || nx >= gw || ny >= gh) continue;
          const nq = ny * gw + nx;
          if (seen[nq] || at(nx, ny) !== k) continue;
          seen[nq] = 1;
          queue[tail++] = nq;
        }
      }
      const count = tail;
      if (count < 90) continue;
      const mx = sx / count;
      const my = sy / count;
      const vxx = sxx / count - mx * mx;
      const vyy = syy / count - my * my;
      const vxy = sxy / count - mx * my;
      let angle = 0.5 * Math.atan2(2 * vxy, vxx - vyy);
      angle = Math.max(-0.62, Math.min(0.62, angle));
      const ca = Math.cos(angle);
      const sa = Math.sin(angle);
      const major = vxx * ca * ca + 2 * vxy * ca * sa + vyy * sa * sa;
      const minor = vxx * sa * sa - 2 * vxy * ca * sa + vyy * ca * ca;
      const long = Math.sqrt(Math.max(major, 0)) * 3.2 * F;
      const thick = Math.sqrt(Math.max(minor, 0)) * 3.2 * F;
      const text = names.get(k).toUpperCase();
      const letters = [...text];
      const size = Math.min(thick * 0.4, (long * 0.82) / (letters.length * 0.74), 50);
      if (size < 10) continue;
      g.save();
      g.translate(mx * F + F / 2, my * F + F / 2);
      g.rotate(angle);
      g.font = `800 ${size.toFixed(1)}px "Libre Franklin", "Helvetica Neue", sans-serif`;
      g.textBaseline = 'middle';
      const widths = letters.map((ch) => g.measureText(ch).width);
      const total = widths.reduce((a, b) => a + b, 0);
      const span = Math.min(long * 0.82, total + (letters.length - 1) * size * 1.1);
      const gap = letters.length > 1 ? Math.max(size * 0.12, (span - total) / (letters.length - 1)) : 0;
      let cx = -(total + gap * (letters.length - 1)) / 2;
      g.fillStyle = 'rgba(16, 14, 12, 0.7)';
      for (let j = 0; j < letters.length; j++) {
        g.fillText(letters[j], cx, 0);
        cx += widths[j] + gap;
      }
      g.restore();
    }
  }

  return { W, H, paint, setRelief };
}
