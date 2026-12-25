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

const LINE = [20, 17, 14];
const FRONT = [214, 34, 26];
const FRONT_DARK = [120, 16, 12];
// A border's ink: full beside it, fading over the next pixels, so it stays smooth up close.
const INK = [1, 0.82, 0.3];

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

const breathe = () => new Promise((done) => setTimeout(done, 0));

/**
 * states: [{abbr, d}], cities: [{x, y, income}]. Works out once which city or state holds each pixel,
 * a little at a time once `go` is there; `ready` tells when `paint` may be called.
 */
export function makeTurf(states, cities, go) {
  const W = Math.round(MAP_W * SCALE);
  const H = Math.round(MAP_H * SCALE);

  const weights = cities.map((c) => {
    const w = 0.75 + Math.min(c.income, 4800) / 4800 * 0.6;
    return 1 / (w * w);
  });
  const state = new Int16Array(W * H).fill(-1);
  const cell = new Int16Array(W * H).fill(-1);
  const reach = REACH * REACH;
  const island = states.map((s) => ISLANDS.has(s.abbr));
  // Worked out in tiles: the borders' wobble is read between the tile's corners, and only the
  // cities that could reach a tile are weighed inside it.
  const T = 8;
  const maxW = Math.max(...weights.map((w) => 1 / Math.sqrt(w)));
  const near = new Int16Array(cities.length);
  const corner = (px, py) => {
    const x = px / SCALE;
    const y = py / SCALE;
    return [x + wobble(x, y), y + wobble(y + 300, x)];
  };
  const cols = Math.ceil(W / T) + 1;
  const share = async () => {
    await go;
    const ids = document.createElement('canvas');
    ids.width = W; ids.height = H;
    const ig = ids.getContext('2d', { willReadFrequently: true });
    ig.scale(SCALE, SCALE);
    states.forEach((s, i) => {
      ig.fillStyle = `rgb(${i + 1},0,0)`;
      ig.fill(new Path2D(s.d));
    });
    const idData = ig.getImageData(0, 0, W, H).data;
    let above = null;
    let since = performance.now();
    for (let ty = 0; ty * T < H + T; ty++) {
      if (performance.now() - since > 8) { await breathe(); since = performance.now(); }
      const row = Array.from({ length: cols }, (_, tx) => corner(tx * T, ty * T));
      if (above) {
        const y0 = (ty - 1) * T;
        for (let tx = 0; tx + 1 < cols; tx++) {
          const x0 = tx * T;
          const [a, b, c, d] = [above[tx], above[tx + 1], row[tx], row[tx + 1]];
          const mx = (a[0] + d[0]) / 2;
          const my = (a[1] + d[1]) / 2;
          let count = 0;
          for (let k = 0; k < cities.length; k++) {
            if (Math.hypot(cities[k].x - mx, cities[k].y - my) < REACH * maxW + 22) near[count++] = k;
          }
          for (let py = y0; py < Math.min(H, y0 + T); py++) {
            const v = (py - y0) / T;
            for (let px = x0; px < Math.min(W, x0 + T); px++) {
              const i = py * W + px;
              if (idData[i * 4 + 3] < 128) continue;
              const st = idData[i * 4] - 1;
              state[i] = st;
              if (island[st]) continue;
              const u = (px - x0) / T;
              const wx = (a[0] * (1 - u) + b[0] * u) * (1 - v) + (c[0] * (1 - u) + d[0] * u) * v;
              const wy = (a[1] * (1 - u) + b[1] * u) * (1 - v) + (c[1] * (1 - u) + d[1] * u) * v;
              let best = -1;
              let bestD = reach;
              for (let q = 0; q < count; q++) {
                const k = near[q];
                const dx = wx - cities[k].x;
                const dy = wy - cities[k].y;
                const dd = (dx * dx + dy * dy) * weights[k];
                if (dd < bestD) { bestD = dd; best = k; }
              }
              cell[i] = best;
            }
          }
        }
      }
      above = row;
    }
  };
  const ready = share();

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
    // How strongly border ink covers a pixel: 0 inside, 1 beside another gang. Negative on a front line.
    const edge = (k, i, x, y) => {
      for (let d = 1; d <= 3; d++) {
        let found = false;
        for (let s = 0; s < 4; s++) {
          const xx = x + (s === 0 ? d : s === 1 ? -d : 0);
          const yy = y + (s === 2 ? d : s === 3 ? -d : 0);
          if (xx < 0 || yy < 0 || xx >= W || yy >= H) continue;
          const o = key[yy * W + xx];
          if (o === -1 || o === k) continue;
          if (war.size && war.has(k * 1000 + o)) return -INK[d - 1];
          found = true;
        }
        if (found) return INK[d - 1];
      }
      return 0;
    };

    const out = document.createElement('canvas');
    out.width = W; out.height = H;
    const og = out.getContext('2d');
    const img = og.createImageData(W, H);
    // One number per pixel; the sea is all ink.
    const px = new Uint32Array(img.data.buffer).fill((255 << 24) | (LINE[2] << 16) | (LINE[1] << 8) | LINE[0]);
    const W3 = W * 3;
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const i = y * W + x;
        const st = state[i];
        if (st < 0) continue;
        const loose = cell[i] < 0;
        const src = loose ? sl[st] : cl[cell[i]];
        if (!src) { px[i] = 0; continue; }
        const k = key[i];
        const f = src.fill;
        let r = f[0];
        let gr = f[1];
        let b = f[2];
        // `w` whitens, `m` multiplies: hatching, land no city holds, lit slopes and shadowed valleys.
        let w = src.pattern !== 'Solid' && hatched(src.pattern, x / SCALE, y / SCALE) ? 0.1 : 0;
        r += (255 - r) * w; gr += (255 - gr) * w; b += (255 - b) * w;
        let m = loose ? 0.72 : 1;
        if (relief) {
          m *= 0.52 + 0.48 * (relief[i * 4] / 128);
          w = (relief[i * 4 + 1] / 255) * 0.1;
          r = r * m + (255 - r * m) * w; gr = gr * m + (255 - gr * m) * w; b = b * m + (255 - b * m) * w;
        } else { r *= m; gr *= m; b *= m; }
        const right = x + 1 < W ? state[i + 1] : st;
        const under = i + W < n ? state[i + W] : st;
        if ((right >= 0 && right !== st) || (under >= 0 && under !== st)) {
          r += (LINE[0] - r) * 0.35; gr += (LINE[1] - gr) * 0.35; b += (LINE[2] - b) * 0.35;
        }
        // Most land lies far from any border: four looks settle it.
        const inside = x > 2 && x + 3 < W && i >= W3 && i + W3 < n &&
          key[i + 3] === k && key[i - 3] === k && key[i + W3] === k && key[i - W3] === k &&
          key[i + 1] === k && key[i - 1] === k && key[i + W] === k && key[i - W] === k &&
          key[i + 2] === k && key[i - 2] === k && key[i + W * 2] === k && key[i - W * 2] === k;
        if (!inside) {
          let e = edge(k, i, x, y);
          let ink = LINE;
          if (e < 0) { ink = ((x + y) >> 2) % 2 ? FRONT : FRONT_DARK; e = -e; }
          if (right < 0 || under < 0 || (x > 0 && state[i - 1] < 0) || (i >= W && state[i - W] < 0)) { ink = LINE; e = 1; }
          r += (ink[0] - r) * e; gr += (ink[1] - gr) * e; b += (ink[2] - b) * e;
        }
        px[i] = (255 << 24) | (Math.min(255, b) << 16) | (Math.min(255, gr) << 8) | Math.min(255, r);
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

  return { W, H, paint, setRelief, ready };
}
