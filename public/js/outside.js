// What lies around the blocks: the sky, the last streets thinning out into gardens and fields, the
// water with the city's lights on it, the roads that lead away. Nothing ends in a straight edge.
import * as THREE from 'three';
import { Walls } from '/js/brick.js';

/** The light of an hour: [the haze that everything melts into, the sky at 8, 30 and 90 degrees]. */
const HOURS = {
  night: [0x33244c, 0x6a3860, 0x23205a, 0x0c0f30],
  dusk: [0xc8806e, 0xf0a870, 0x8a5f88, 0x34406e],
  day: [0xf2c890, 0xf8dca8, 0xb4c8cc, 0x5a96c4],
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
        g.strokeStyle = 'rgba(60,76,50,0.45)';
        g.strokeRect(x, y, 64, 64);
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

/** The sea, from a shore that bends once the quays are behind it, to the horizon. */
export function seaShape(keep, shore, quay, rand) {
  const [a, b, c] = [rand() * 6, rand() * 6, rand() * 6];
  const edge = (x) => {
    const far = Math.max(0, Math.abs(x) - quay);
    const k = Math.min(1, far / 200);
    return shore + k * (Math.sin(x * 0.011 + a) * 46 + Math.sin(x * 0.027 + b) * 20 + Math.sin(x * 0.0041 + c) * 90);
  };
  const [p, uv, line] = [[], [], []];
  const step = 24;
  for (let x = -2100; x < 2100; x += step) {
    const [z0, z1] = [edge(x), edge(x + step)];
    for (const [q, z] of [[x, z0], [x + step, z1], [x + step, -2100], [x, z0], [x + step, -2100], [x, -2100]]) { p.push(q, 0, z); uv.push(q / 190, z / 190); }
    line.push([x, z0, x + step, z1]);
  }
  const geo = keep(new THREE.BufferGeometry());
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
  geo.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(p.length).map((_, i) => (i % 3 === 1 ? 1 : 0)), 3));
  geo.setAttribute('uv', new THREE.BufferAttribute(new Float32Array(uv), 2));
  return { geo, edge, line };
}

/** The edge of the sea, `w` wide on the land side and a little less in the water: sand, foam. */
export function shoreBand(kit, line, w, color, y) {
  const p = [];
  for (const [x0, z0, x1, z1] of line) {
    if (Math.abs(x0) > 1400) continue;
    for (const [x, z] of [[x0, z0 + w], [x1, z1 + w], [x1, z1 - w * 0.2], [x0, z0 + w], [x1, z1 - w * 0.2], [x0, z0 - w * 0.2]]) p.push(x, 0, z);
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
  geo.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(p.length).map((_, i) => (i % 3 === 1 ? 1 : 0)), 3));
  kit.add(geo, color, 0, y, 0);
}

/** Boats: a tug with its lamp by night, sails by day. */
export function boats(kit, spots, night) {
  spots.forEach(([x, z], i) => {
    if (night || i % 2) {
      kit.box(17, 3, 6, [0x8a2f2a, 0x2f4a5a, 0x3a3a44][i % 3], x, 0, z); kit.box(6, 4, 4.4, 0xe8e0d0, x - 2, 3, z); kit.box(6.4, 1.4, 4.6, night ? 0xffd890 : 0x4a5a6a, x - 2, 4.8, z, night); kit.post(1, 1, 4, 0x2a2628, x + 2.6, 3, z);
      if (night) { kit.walls.light(x, 5, z + 3, 22, 18, 0xffc070, 0.6, true); kit.walls.light(x, 0.5, z + 20, 8, 44, 0xffb060, 0.4); }
    } else {
      kit.box(12, 1.6, 3.6, 0xf4efe2, x, 0, z);
      kit.add(new THREE.CylinderGeometry(0.05, 5, 15, 3).scale(1, 1, 0.12), 0xfffaf0, x, 9.4, z);
    }
  });
}

/**
 * The last streets. Which cells of the grid outside the city are built on, thinner and thinner:
 * [{i, j, c, ring}]. `keepOut(i, j)` holds the water and the landmark free.
 */
export function lastStreets({ grid, rings, rand, at, keepOut, odds = [1, 0.97, 0.78, 0.45] }) {
  const cells = [];
  for (let i = -rings; i < grid + rings; i++) {
    for (let j = -rings; j < grid + rings; j++) {
      const ring = Math.max(-i, i - grid + 1, -j, j - grid + 1);
      if (ring <= 0 || keepOut(i, j)) continue;
      if (rand() > odds[ring]) continue;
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
export function farLights({ keep, scene, glow, rand, from, to, wet, order = 0, strength = 1, size = 17, roads = true }) {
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
  // Roads a few blocks apart, each lit for as long as somebody lives along it; and windows in between.
  for (let a = -to; a < to; a += 54) {
    const main = roads && Math.round(a / 54) % 3 === 0;
    for (let b = -to; b < to; b += main ? 13.5 : 27) {
      const [u, v] = [Math.sin(a * 0.013 + b * 0.007) + Math.sin(b * 0.011 - a * 0.004), Math.sin(b * 0.009 - a * 0.012) + Math.sin(a * 0.006 + b * 0.01 + 2)];
      // Close to the city every street is lit; further out only the long roads are.
      const near = 1 - (Math.hypot(a, b) - from) / (to - from);
      const lit = () => rand() < near * near * 1.2;
      if ((main && rand() < 0.4 + near) || u > 0.5 || lit()) put(a + rand() * 4, b + rand() * 12, (main ? 0.45 : 0.22) + rand() * 0.5);
      if ((main && rand() < 0.4 + near) || v > 0.5 || lit()) put(b + rand() * 12, a + rand() * 4, (main ? 0.45 : 0.22) + rand() * 0.5);
      if (rand() < 0.1 + near * 0.3) put(a + rand() * 54, b + rand() * 27, 0.15 + rand() * 0.35);
    }
  }
  const geo = keep(new THREE.BufferGeometry());
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
  geo.setAttribute('color', new THREE.BufferAttribute(new Float32Array(c), 3));
  const points = new THREE.Points(geo, keep(new THREE.PointsMaterial({ map: glow, vertexColors: true, size, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, fog: false })));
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
      for (const [s, color] of [[-0.45, 0xffe6bc], [0.45, 0xff3a24]]) kit.walls.light(at.x + t.z * w * s, 1.1, at.z - t.x * w * s, 4 + Math.abs(t.x) * 13, 4 + Math.abs(t.z) * 13, color, 0.42 * far + 0.1);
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

/**
 * The other side of the river, for the player's own streets: towers that rise out of the evening haze
 * and a bridge that is only a string of lamps. Drawn after the mist, which hides their feet.
 */
export function farSide({ keep, scene, rand, half }) {
  const [towers, lamps] = [new Walls(true, 'town'), new Walls(true)];
  const fronts = [['t_step', 23, 87], ['t_glass', 27, 95], ['t_slab', 27, 66], ['t_proj', 30, 58], ['t_step', 23, 87], ['t_glass', 27, 95]];
  for (let row = 0; row < 3; row++) {
    for (let x = -470; x < 470; x += 31 + rand() * 20) {
      // Highest where the middle of town must be, and nothing on the water between here and there.
      const hill = Math.exp(-(((x + 60) / 190) ** 2)) + 0.55 * Math.exp(-(((x - 230) / 90) ** 2));
      const [front, w, h0] = fronts[Math.floor(rand() * fronts.length)];
      const h = h0 * (0.42 + hill * (0.8 + rand() * 0.8) + rand() * 0.2);
      const z = -half - 78 - row * 58 - rand() * 26;
      const tint = new THREE.Color([0xffffff, 0xffe0d0, 0xd8dcff][row]).multiplyScalar(1.25 - row * 0.22).getHex();
      const part = [0, Math.max(0, 1 - h / h0), 1, 1];
      const look = { front, cut: part, top: 'm_dot', tint, tar: 0x3a3048 };
      towers.box(w, h, 24, x, 0, z, look);
      if (front === 't_step' && h > 80) {
        towers.box(w * 0.62, h * 0.2, 14, x, h, z, { ...look, cut: [0.15, 0.7, 0.85, 1] });
        lamps.light(x, h * 1.18, z + 8, 34, 34, 0xffa850, 0.5, true);
      }
      if (h > 95) lamps.light(x, h * 1.24 + 6, z, 9, 9, 0xff3b30, 0.9, true);
    }
  }
  // The last light of the day behind them, and their own on the haze at their feet.
  lamps.light(-60, 130, -half - 230, 1300, 260, 0xc04a5a, 0.42, true);
  lamps.light(-40, 46, -half - 62, 1000, 92, 0xff7a40, 0.26, true);
  // Two towers and the cables between them, off to the right.
  const [bx, bz] = [half + 60, -half - 40];
  for (let i = -26; i <= 26; i++) {
    const u = i / 13;
    const sag = Math.abs(u) <= 1 ? u * u : Math.max(0, 1 - (Math.abs(u) - 1)) ** 2;
    const [x, z] = [bx + i * 6.4, bz - i * 2.6];
    lamps.light(x, 26 + sag * 58, z, 6, 6, 0xffe6b8, 0.9, true);
    if (i % 2 === 0) lamps.light(x, 22, z, 7, 7, 0xffa048, 0.7, true);
    if (i === -13 || i === 13) for (let y = 24; y < 86; y += 8) lamps.light(x, y, z, 8, 9, 0x9ab8ff, 0.5, true);
  }
  const mesh = towers.mesh(keep);
  Object.assign(mesh.material, { transparent: true, fog: false });
  mesh.material.onBeforeCompile = (s) => {
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying float vUp;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvUp = position.y;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying float vUp;')
      .replace('#include <color_fragment>', '#include <color_fragment>\ndiffuseColor.a *= smoothstep(4.0, 78.0, vUp) * 0.92;');
  };
  mesh.castShadow = false;
  const lights = lamps.glow(keep);
  mesh.renderOrder = 22;
  lights.renderOrder = 23;
  scene.add(mesh, lights);
}
