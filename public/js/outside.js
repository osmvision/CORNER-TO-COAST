// What lies around the blocks: the sky, the last streets thinning out into gardens and fields, the
// water with the city's lights on it, the roads that lead away. Nothing ends in a straight edge.
import * as THREE from 'three';

/** The light of an hour: [the haze that everything melts into, the sky at 8, 30 and 90 degrees]. */
const HOURS = {
  night: [0x2b2142, 0x54305a, 0x1c1c48, 0x0a0d28],
  dusk: [0xc07a72, 0xe29a70, 0x8a5f88, 0x34406e],
  day: [0xe6bf98, 0xf0d2a8, 0xa9bcc6, 0x5488b4],
};
const COLD = { day: [0xccd8e4, 0xe8dcd4, 0xa4bed4, 0x5a8cba] };
export const hourOf = (hour) => (hour >= 19 || hour < 6 ? 'night' : hour < 9 || hour >= 17 ? 'dusk' : 'day');
export const skyOf = (when, theme) => (theme.snow && COLD[when]) || HOURS[when];

/** A dome of colour around whoever looks, with a few stars by night. */
export function skyDome(keep, colors, night, rand) {
  const geo = keep(new THREE.SphereGeometry(900, 24, 24));
  const stops = [[-90, colors[0]], [0, colors[0]], [8, colors[1]], [30, colors[2]], [90, colors[3]]].map(([a, c]) => [a, new THREE.Color(c)]);
  const at = geo.attributes.position;
  const all = new Float32Array(at.count * 3);
  const c = new THREE.Color();
  for (let i = 0; i < at.count; i++) {
    const a = THREE.MathUtils.radToDeg(Math.asin(THREE.MathUtils.clamp(at.getY(i) / 900, -1, 1)));
    const k = Math.max(1, stops.findIndex(([b]) => b >= a - 0.01));
    const [[a0, c0], [a1, c1]] = [stops[k - 1], stops[k]];
    c.copy(c0).lerp(c1, THREE.MathUtils.clamp((a - a0) / (a1 - a0), 0, 1)).toArray(all, i * 3);
  }
  geo.setAttribute('color', new THREE.BufferAttribute(all, 3));
  const plain = { fog: false, depthWrite: false, depthTest: false };
  const dome = new THREE.Mesh(geo, keep(new THREE.MeshBasicMaterial({ ...plain, vertexColors: true, side: THREE.BackSide })));
  dome.renderOrder = -10;
  const group = [dome];
  if (night) {
    const p = [];
    for (let i = 0; i < 160; i++) {
      const [t, y] = [rand() * Math.PI * 2, 0.16 + rand() * 0.8];
      const r = Math.sqrt(1 - y * y);
      p.push(Math.cos(t) * r * 880, y * 880, Math.sin(t) * r * 880);
    }
    const dots = keep(new THREE.BufferGeometry());
    dots.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
    const stars = new THREE.Points(dots, keep(new THREE.PointsMaterial({ ...plain, color: 0xc8cce8, size: 1.5, sizeAttenuation: false, transparent: true, opacity: 0.8 })));
    stars.renderOrder = -9;
    group.push(stars);
  }
  // It goes where the eye goes: nobody can fly out of it.
  for (const m of group) {
    m.frustumCulled = false;
    m.onBeforeRender = (r, s, camera) => m.matrixWorld.copyPosition(camera.matrixWorld);
  }
  return group;
}

function painted(keep, w, h, draw) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  draw(c.getContext('2d'), w, h);
  const t = keep(new THREE.CanvasTexture(c));
  t.colorSpace = THREE.SRGBColorSpace;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.anisotropy = 4;
  return t;
}

/** The country around a city: worn earth in patches, or fields. */
export function landPicture(keep, rand, green) {
  return painted(keep, 512, 512, (g, w) => {
    g.fillStyle = '#b8b8b8';
    g.fillRect(0, 0, w, w);
    if (green) {
      // Fields: strips of one tone, laid out by people.
      for (let x = 0; x < w; x += 64) for (let y = 0; y < w; y += 64) {
        const v = 150 + Math.floor(rand() * 80);
        g.fillStyle = `rgb(${v + 12},${v + 6},${v - 26})`;
        g.fillRect(x, y, 64, 64);
        g.strokeStyle = `rgba(60,60,50,${rand() * 0.35})`;
        const flat = rand() < 0.5;
        for (let k = 4; k < 64; k += 6) { g.beginPath(); g.moveTo(flat ? x : x + k, flat ? y + k : y); g.lineTo(flat ? x + 64 : x + k, flat ? y + k : y + 64); g.stroke(); }
        g.strokeStyle = 'rgba(40,56,40,0.7)';
        g.lineWidth = 2; g.strokeRect(x, y, 64, 64); g.lineWidth = 1;
      }
    }
    for (let i = 0; i < 260; i++) {
      const [x, y, r] = [rand() * w, rand() * w, 6 + rand() * 40];
      const v = rand() < 0.5 ? 255 : 40;
      // Drawn again past the edge, so that the picture meets itself.
      for (const dx of [0, w]) for (const dy of [0, w]) {
        const q = g.createRadialGradient(x - dx, y - dy, 0, x - dx, y - dy, r);
        q.addColorStop(0, `rgba(${v},${v},${v},0.13)`); q.addColorStop(1, `rgba(${v},${v},${v},0)`);
        g.fillStyle = q; g.fillRect(x - dx - r, y - dy - r, r * 2, r * 2);
      }
    }
  });
}

/** Water: short bright strokes, close together, as wind leaves them. */
export function waterPicture(keep, rand) {
  return painted(keep, 512, 512, (g, w) => {
    g.fillStyle = '#8c8c8c';
    g.fillRect(0, 0, w, w);
    for (let i = 0; i < 900; i++) {
      const [x, y, l] = [rand() * w, rand() * w, 8 + rand() * 34];
      const v = rand() < 0.62 ? 255 : 30;
      g.fillStyle = `rgba(${v},${v},${v},${0.06 + rand() * 0.2})`;
      for (const dx of [0, w]) g.fillRect(x - dx, y, l, 1 + rand() * 1.6);
    }
  });
}

/**
 * The last streets. Which cells of the grid outside the city are built on, thinner and thinner:
 * [{i, j, c, ring}]. `keepOut(i, j)` holds the water and the landmark free.
 */
export function lastStreets({ grid, rings, rand, at, keepOut }) {
  const cells = [];
  for (let i = -rings; i < grid + rings; i++) {
    for (let j = -rings; j < grid + rings; j++) {
      const ring = Math.max(-i, i - grid + 1, -j, j - grid + 1);
      if (ring <= 0 || keepOut(i, j)) continue;
      if (rand() > [1, 0.97, 0.78, 0.45][ring]) continue;
      cells.push({ i, j, c: at(i, j), ring });
    }
  }
  return cells;
}

/** What stands on one of the last blocks. Drawn plainly: it is far away. */
export function lastBlock(town, cell, tall) {
  const { rand } = town;
  const odds = cell.ring === 1 ? { rows: 5, homes: 1.5, park: 0.5, lot: 0.7, works: 0.8, ring: 1.4 } : cell.ring === 2 ? { homes: 5, rows: 1.6, park: 0.8, works: 0.4 } : { homes: 5, park: 1 };
  const name = town.weighed(odds);
  town.fill(name, cell.c, name === 'works' ? 24 : 15 + rand() * tall);
}

/** Lamps along streets that nobody drew: the suburbs by night, out to where the haze takes them. */
export function farLights({ keep, scene, glow, rand, from, to, wet, order = 0, strength = 1 }) {
  const [p, c] = [[], []];
  const ink = new THREE.Color();
  const put = (x, z, bright) => {
    const r = Math.hypot(x, z);
    if (r > to || Math.max(Math.abs(x), Math.abs(z)) < from || wet(x, z)) return;
    const k = bright * (1 - (r - from) / (to - from)) ** 1.5 * strength;
    if (k < 0.02) return;
    ink.set(rand() < 0.75 ? 0xffa850 : rand() < 0.6 ? 0xffe2b0 : 0x9ac4ff).multiplyScalar(k);
    p.push(x, 5, z); c.push(ink.r, ink.g, ink.b);
  };
  // Streets a block apart, their lamps never quite in step.
  for (let a = -to; a < to; a += 54) {
    const [u, v] = [rand() * 0.6, rand() * 0.6];
    for (let b = -to; b < to; b += 27) {
      if (rand() > u) put(a + rand() * 3, b + rand() * 8, 0.35 + rand() * 0.6);
      if (rand() > v) put(b + rand() * 8, a + rand() * 3, 0.35 + rand() * 0.6);
    }
  }
  const geo = keep(new THREE.BufferGeometry());
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
  geo.setAttribute('color', new THREE.BufferAttribute(new Float32Array(c), 3));
  const points = new THREE.Points(geo, keep(new THREE.PointsMaterial({ map: glow, vertexColors: true, size: 34, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, fog: false })));
  points.frustumCulled = false;
  points.renderOrder = order;
  scene.add(points);
}

/** A road out of the city, bending as it goes, with the lights of its cars. `way`: [[x, z], ...]. */
export function highway(kit, way, night) {
  const line = new THREE.CatmullRomCurve3(way.map(([x, z]) => new THREE.Vector3(x, 0, z)));
  const n = Math.round(line.getLength() / 26);
  const w = 11;
  let last = null;
  const p = [];
  const lamps = [];
  for (let i = 0; i <= n; i++) {
    const at = line.getPoint(i / n);
    const t = line.getTangent(i / n);
    const now = [[at.x + t.z * w, at.z - t.x * w], [at.x - t.z * w, at.z + t.x * w]];
    if (last) for (const [x, z] of [last[0], now[1], now[0], last[0], last[1], now[1]]) p.push(x, 0, z);
    last = now;
    const far = 1 - i / n;
    if (night) {
      for (const [s, color] of [[-0.45, 0xffe6bc], [0.45, 0xff3a24]]) kit.walls.light(at.x + t.z * w * s, 1.1, at.z - t.x * w * s, 7 + Math.abs(t.x) * 16, 7 + Math.abs(t.z) * 16, color, 0.55 * far + 0.12);
      if (i % 2 === 0) lamps.push([at.x + t.z * (w + 2), at.z - t.x * (w + 2), far]);
    }
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
  geo.computeVertexNormals();
  // Whichever way it runs, its face is up.
  geo.attributes.normal.array.forEach((_, i, a) => { a[i] = i % 3 === 1 ? 1 : 0; });
  kit.add(geo, 0x4c4854, 0, 0.2, 0);
  for (const [x, z, far] of lamps) kit.walls.light(x, 1.4, z, 30, 30, 0xff9a48, 0.3 * far);
}
