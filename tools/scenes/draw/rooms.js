// Rooms the story needs and no free pack has, built as simple 3D sets. render.mjs photographs them,
// ink.py turns the photographs into printed drawings.
import * as T from '/three/three.module.min.js';

const W = 2200, H = 1188;
let scene, camera, meshes;

function mesh(geo, color, x, y, z, o = {}) {
  const mat = o.glow
    ? new T.MeshBasicMaterial({ color })
    : new T.MeshLambertMaterial({ color, side: o.both ? T.DoubleSide : T.FrontSide, map: o.map ?? null });
  const m = new T.Mesh(geo, mat);
  m.position.set(x, y, z);
  if (o.rx) m.rotation.x = o.rx;
  if (o.ry) m.rotation.y = o.ry;
  if (o.rz) m.rotation.z = o.rz;
  m.castShadow = !o.glow && !o.noCast;
  m.receiveShadow = !o.glow;
  m.userData.noInk = o.noInk;
  (o.in ?? scene).add(m);
  meshes.push(m);
  return m;
}
const box = (w, h, d, color, x, y, z, o) => mesh(new T.BoxGeometry(w, h, d), color, x, y, z, o);
const cyl = (r, h, color, x, y, z, o = {}) => mesh(new T.CylinderGeometry(o.top ?? r, r, h, o.seg ?? 28, 1, !!o.open), color, x, y, z, o);
const ball = (r, color, x, y, z, o) => mesh(new T.SphereGeometry(r, 28, 20), color, x, y, z, o);
const ring = (r, t, color, x, y, z, o) => mesh(new T.TorusGeometry(r, t, 12, 40, o?.arc ?? Math.PI * 2), color, x, y, z, o);
function group(x, y, z, ry = 0) {
  const g = new T.Group();
  g.position.set(x, y, z);
  g.rotation.y = ry;
  scene.add(g);
  return g;
}
/** A flat shape with holes, thick enough to cast a shadow. */
function cut(points, holes, depth, color, x, y, z, o) {
  const s = new T.Shape(points.map(([a, b]) => new T.Vector2(a, b)));
  for (const h of holes) s.holes.push(h);
  return mesh(new T.ExtrudeGeometry(s, { depth, bevelEnabled: false, curveSegments: 24 }), color, x, y, z, o);
}
function hole(x, y, w, h) {
  const p = new T.Path();
  p.moveTo(x, y); p.lineTo(x + w, y); p.lineTo(x + w, y + h); p.lineTo(x, y + h); p.closePath();
  return p;
}
function arch(x, y, w, h, P = T.Path) {
  // A pointed church window: straight sides, two curves meeting at the top.
  const p = new P();
  p.moveTo(x, y); p.lineTo(x + w, y); p.lineTo(x + w, y + h * 0.6);
  p.quadraticCurveTo(x + w, y + h * 0.86, x + w / 2, y + h);
  p.quadraticCurveTo(x, y + h * 0.86, x, y + h * 0.6);
  p.closePath();
  return p;
}
function tiles(n, m, a, b) {
  const c = document.createElement('canvas');
  c.width = n * 64; c.height = m * 64;
  const g = c.getContext('2d');
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) {
    g.fillStyle = (i + j) % 2 ? a : b;
    g.fillRect(i * 64, j * 64, 64, 64);
  }
  const t = new T.CanvasTexture(c);
  t.colorSpace = T.SRGBColorSpace;
  t.anisotropy = 16;
  return t;
}
function planks(n, a, b, vertical = true) {
  const c = document.createElement('canvas');
  c.width = c.height = 1024;
  const g = c.getContext('2d');
  g.fillStyle = a; g.fillRect(0, 0, 1024, 1024);
  g.fillStyle = b;
  for (let i = 0; i < n; i++) vertical ? g.fillRect((i * 1024) / n, 0, 4, 1024) : g.fillRect(0, (i * 1024) / n, 1024, 4);
  const t = new T.CanvasTexture(c);
  t.colorSpace = T.SRGBColorSpace;
  t.anisotropy = 16;
  return t;
}
const floor = (w, d, map, color = 0xffffff) => mesh(new T.PlaneGeometry(w, d), color, 0, 0, 0, { rx: -Math.PI / 2, map, noCast: true });
function ambient(sky, ground, k) { scene.add(new T.HemisphereLight(sky, ground, k)); }
function spot(x, y, z, tx, ty, tz, color, k, angle = 0.6, soft = 0.4, shadow = true) {
  const l = new T.SpotLight(color, k, 0, angle, soft, 1.2);
  l.position.set(x, y, z);
  l.target.position.set(tx, ty, tz);
  l.castShadow = shadow;
  l.shadow.mapSize.set(4096, 4096);
  l.shadow.bias = -0.0004;
  l.shadow.normalBias = 0.02;
  l.shadow.radius = 5;
  scene.add(l, l.target);
}
function bulb(x, y, z, color, k, dist = 0) { const l = new T.PointLight(color, k, dist, 1.6); l.position.set(x, y, z); scene.add(l); }
/** Light you can see in the air. */
function beam(points, color, opacity) {
  const g = new T.BufferGeometry().setFromPoints(points.map((p) => new T.Vector3(...p)));
  g.setIndex([0, 1, 2, 0, 2, 3]);
  const m = new T.Mesh(g, new T.MeshBasicMaterial({ color, transparent: true, opacity, side: T.DoubleSide, depthWrite: false, blending: T.AdditiveBlending }));
  m.userData.air = true;
  scene.add(m);
}
function look(x, y, z, tx, ty, tz, fov) {
  camera = new T.PerspectiveCamera(fov, W / H, 0.05, 80);
  camera.position.set(x, y, z);
  camera.lookAt(tx, ty, tz);
}

const ROOMS = {
  diner() {
    look(0.7, 1.75, 4.6, -0.25, 1.15, -2, 50);
    floor(12, 16, tiles(20, 27, '#3a3632', '#a49a88'));
    box(12, 0.1, 16, 0x6d675f, 0, 3.25, 0);
    // Back wall, with the hatch to the kitchen.
    cut([[-6, 0], [6, 0], [6, 3.3], [-6, 3.3]], [hole(-3.4, 1.35, 1.9, 0.75)], 0.15, 0x8f8577, 0, 0, -5.2);
    box(2.1, 0.06, 0.4, 0xb7b0a4, -2.45, 1.33, -5);
    box(1.9, 0.75, 0.05, 0xe6b566, -2.45, 1.72, -5.6, { glow: true });
    for (let i = 0; i < 4; i++) box(0.2, 0.26, 0.01, 0xe9e0cc, -3.1 + i * 0.42, 1.94, -5.0, { rz: (i % 2 ? 1 : -1) * 0.04 });
    // Window wall with the night outside.
    const right = cut([[-8, 0], [8, 0], [8, 3.3], [-8, 3.3]], [hole(-4.6, 0.95, 2.6, 1.7), hole(-1.6, 0.95, 2.6, 1.7), hole(1.4, 0.95, 2.6, 1.7)], 0.16, 0x8f8577, 3, 0, 0, { ry: -Math.PI / 2 });
    right.position.x = 3.1;
    box(0.05, 3, 16, 0x2b3540, 3.9, 1.6, 0, { glow: true });
    for (const [z, y, h] of [[-3.9, 1.5, 0.8], [-3.1, 1.9, 1.4], [-0.6, 1.6, 1.0], [0.3, 1.8, 1.2]]) box(0.04, h, 0.5, 0x161b20, 3.8, y - 0.3, z, { glow: true });
    for (const [z, y] of [[-3.75, 1.6], [-3.0, 2.2], [-3.2, 1.8], [-0.55, 1.75], [0.35, 1.95]]) box(0.03, 0.14, 0.1, 0xe8b862, 3.76, y, z, { glow: true });
    for (const z of [-3.3, -0.3]) { box(0.08, 1.7, 0.06, 0x4b443d, 3.05, 1.8, z); box(0.3, 0.05, 2.7, 0xb7b0a4, 2.98, 0.95, z); }
    box(0.1, 3.3, 16, 0x8f8577, -5.3, 1.65, 0); box(0.35, 0.05, 5, 0xb7b0a4, -5.1, 1.75, -1.6); box(0.35, 0.05, 5, 0xb7b0a4, -5.1, 2.2, -1.6);
    for (let i = 0; i < 16; i++) { cyl(0.07, 0.12, 0xe9e0cc, -5.08, 1.84, 0.6 - i * 0.28); if (i % 3) cyl(0.12, 0.05, 0xd5ccbb, -5.08, 2.25, 0.6 - i * 0.28); }
    // Counter, stools, and what stands on it.
    box(1.0, 1.0, 7.6, 0x7b2c25, -2.3, 0.5, -1.2);
    for (let i = 0; i < 3; i++) box(0.03, 0.05, 7.6, 0xc9c1b2, -1.79, 0.28 + i * 0.24, -1.2);
    box(1.25, 0.08, 7.8, 0xd5ccbb, -2.25, 1.05, -1.2);
    for (let i = 0; i < 6; i++) {
      const z = 1.7 - i * 1.15;
      cyl(0.05, 0.62, 0xb7b0a4, -1.15, 0.31, z); cyl(0.2, 0.04, 0xb7b0a4, -1.15, 0.02, z);
      cyl(0.23, 0.1, 0x8a2f27, -1.15, 0.69, z); cyl(0.24, 0.04, 0xcfc7b8, -1.15, 0.63, z);
    }
    box(1.1, 0.95, 3.4, 0x5b544b, -4.6, 0.47, -3.0);
    box(0.7, 0.75, 0.5, 0xb9b2a5, -4.3, 1.32, -3.1); cyl(0.12, 0.2, 0x3a2a20, -4.0, 1.12, -2.72);
    cyl(0.3, 0.3, 0xe5dcc8, -2.35, 1.27, -2.9, { open: true, both: true }); cyl(0.32, 0.03, 0xcfc7b8, -2.35, 1.43, -2.9); cyl(0.26, 0.12, 0xb07a3c, -2.35, 1.16, -2.9);
    for (const z of [0.6, -1.5]) { box(0.14, 0.17, 0.2, 0xcfc7b8, -1.95, 1.17, z); cyl(0.035, 0.18, 0xa52a20, -1.95, 1.18, z - 0.22, { top: 0.025 }); cyl(0.035, 0.18, 0xd8a640, -1.95, 1.18, z - 0.32, { top: 0.025 }); }
    cyl(0.06, 0.1, 0xe9e0cc, -1.85, 1.14, 1.15); cyl(0.1, 0.015, 0xe9e0cc, -1.85, 1.095, 1.15);
    // Booths under the windows.
    for (const z of [-3.6, -1.35, 0.9]) {
      for (const s of [-1, 1]) {
        box(1.5, 0.46, 0.5, 0x7b2c25, 2.2, 0.23, z + s * 0.72); box(1.5, 0.75, 0.14, 0x8a2f27, 2.2, 0.8, z + s * 0.98);
        box(1.54, 0.05, 0.18, 0xcfc7b8, 2.2, 1.19, z + s * 0.98);
      }
      box(1.3, 0.05, 0.75, 0xd5ccbb, 2.25, 0.78, z); cyl(0.05, 0.76, 0xb7b0a4, 2.25, 0.38, z);
      cyl(0.033, 0.18, 0xa52a20, 2.7, 0.89, z, { top: 0.024 }); box(0.12, 0.14, 0.16, 0xcfc7b8, 2.72, 0.87, z + 0.18);
      cyl(0.2, 0.18, 0x2f4a40, 2.2, 2.2, z, { top: 0.07 }); cyl(0.012, 1, 0x1c1a18, 2.2, 2.75, z); ball(0.07, 0xfff0c8, 2.2, 2.12, z, { glow: true });
      spot(2.2, 2.1, z, 2.2, 0, z, 0xffd9a0, 11, 0.85, 0.7, z > -3);
    }
    cyl(0.05, 0.09, 0xe9e0cc, 1.95, 0.85, 0.85); cyl(0.05, 0.09, 0xe9e0cc, 2.25, 0.85, 1.05);
    for (const z of [0.6, -1.6, -3.8]) { cyl(0.24, 0.2, 0x2f4a40, -2.2, 2.3, z, { top: 0.08 }); cyl(0.012, 0.9, 0x1c1a18, -2.2, 2.8, z); ball(0.08, 0xfff0c8, -2.2, 2.2, z, { glow: true }); bulb(-2.0, 2.0, z, 0xffd9a0, 5); }
    cyl(0.3, 0.06, 0xe9e0cc, 0.6, 2.35, -5.0, { rx: Math.PI / 2 }); ring(0.3, 0.03, 0x2b2622, 0.6, 2.35, -4.97);
    box(0.02, 0.2, 0.01, 0x1c1a18, 0.6, 2.43, -4.95); box(0.015, 0.15, 0.01, 0x1c1a18, 0.66, 2.36, -4.95, { rz: -1.9 });
    box(0.95, 2.1, 0.08, 0x5a3a2c, 0.6 + 1.3, 1.05, -5.02); box(0.6, 0.8, 0.03, 0xb58d55, 1.9, 1.5, -4.97);
    ambient(0xb9b0a2, 0x40352c, 0.75);
    spot(8, 4.2, 2.5, 1.0, 0, -1.4, 0x9fb4c4, 22, 0.5, 0.5);
  },

  hospital() {
    look(-1.75, 1.7, 2.75, 0.45, 0.95, -1.7, 47);
    floor(10, 12, tiles(17, 20, '#8d9189', '#a3a69b'));
    box(10, 0.1, 12, 0xb0afa5, 0, 3.3, 0);
    cut([[-5, 0], [5, 0], [5, 3.3], [-5, 3.3]], [hole(-2.7, 1.15, 1.9, 1.6)], 0.16, 0xa9aaa0, 0, 0, -3.2);
    box(10, 1.1, 0.06, 0x738780, 0, 0.55, -3.01); box(10, 0.06, 0.09, 0x565f5b, 0, 1.11, -3.0);
    box(0.06, 3.3, 12, 0xa9aaa0, 3.0, 1.65, 0); box(0.06, 1.1, 12, 0x738780, 2.96, 0.55, 0); box(0.09, 0.06, 12, 0x565f5b, 2.95, 1.11, 0);
    box(0.06, 3.3, 12, 0xa9aaa0, -3.6, 1.65, 0);
    // Window with half-closed blinds; the light falls across the bed.
    box(2.2, 2, 0.02, 0xcfd9d6, -1.75, 1.95, -3.9, { glow: true });
    for (let i = 0; i < 13; i++) box(1.94, 0.02, 0.07, 0xd8d6c8, -1.75, 2.72 - i * 0.082, -3.0, { rx: 0.5 });
    box(0.06, 1.6, 0.06, 0x565f5b, -1.75, 1.95, -3.1); box(2.1, 0.07, 0.22, 0xb9b9ad, -1.75, 1.12, -2.95);
    // Bed.
    const b = group(1.35, 0, -1.2, 0);
    box(1.1, 0.12, 2.3, 0x8b9490, 0, 0.5, 0, { in: b }); box(1.04, 0.18, 2.2, 0xdedbcd, 0, 0.65, 0, { in: b });
    box(1.1, 0.2, 1.45, 0x7f9a96, 0, 0.68, 0.36, { in: b }); box(1.12, 0.1, 0.28, 0xe9e5d6, 0, 0.75, -0.36, { in: b });
    const pil = ball(0.34, 0xece8da, 0, 0.84, -0.84, { in: b }); pil.scale.set(1.1, 0.34, 0.62);
    for (const z of [-1.18, 1.18]) {
      for (const x of [-0.52, 0.52]) cyl(0.028, z < 0 ? 1.25 : 0.95, 0xc7c8be, x, z < 0 ? 0.65 : 0.5, z, { in: b });
      const top = z < 0 ? 1.27 : 0.97;
      cyl(0.028, 1.08, 0xc7c8be, 0, top, z, { rz: Math.PI / 2, in: b }); cyl(0.02, 1.04, 0xc7c8be, 0, 0.72, z, { rz: Math.PI / 2, in: b });
      for (let i = -2; i < 3; i++) cyl(0.014, top - 0.72, 0xc7c8be, i * 0.18, (top + 0.72) / 2, z, { in: b });
    }
    for (const y of [0.86, 1.0]) cyl(0.018, 1.1, 0xc7c8be, -0.56, y, -0.3, { rx: Math.PI / 2, in: b });
    for (const z of [-0.84, -0.3, 0.24]) cyl(0.014, 0.42, 0xc7c8be, -0.56, 0.8, z, { in: b });
    box(0.3, 0.36, 0.015, 0xd9d2bd, 0, 0.78, 1.215, { in: b });
    // Drip, heart monitor, bedside table.
    cyl(0.018, 2.05, 0xc7c8be, 0.45, 1.02, -2.0); cyl(0.22, 0.03, 0x8b9490, 0.45, 0.03, -2.0); box(0.34, 0.02, 0.02, 0xc7c8be, 0.45, 2.04, -2.0);
    box(0.17, 0.26, 0.05, 0xdfe6df, 0.32, 1.86, -2.0); cyl(0.006, 0.85, 0xdfe6df, 0.42, 1.32, -1.96, { rz: 0.22 });
    box(0.5, 0.78, 0.45, 0xb8b6a8, 2.4, 0.39, -2.6); box(0.52, 0.42, 0.36, 0x59615e, 2.4, 1.0, -2.65); box(0.36, 0.26, 0.02, 0x1d2a26, 2.35, 1.03, -2.46, { glow: true });
    [[-0.16, 0], [-0.08, 0], [-0.05, 0.08], [-0.01, -0.06], [0.03, 0.02], [0.07, 0], [0.16, 0]].forEach((p, i, a) => {
      if (!i) return;
      const [x0, y0] = a[i - 1], dx = p[0] - x0, dy = p[1] - y0;
      box(Math.hypot(dx, dy) + 0.008, 0.012, 0.004, 0xbfe6c8, 2.35 + (x0 + p[0]) / 2, 1.03 + (y0 + p[1]) / 2, -2.445, { glow: true, rz: Math.atan2(dy, dx), noInk: true });
    });
    box(0.55, 0.04, 0.42, 0x8a7a62, 0.0, 0.76, -2.55); for (const [x, z] of [[-0.24, -0.17], [0.24, -0.17], [-0.24, 0.17], [0.24, 0.17]]) cyl(0.018, 0.75, 0xc7c8be, x, 0.375, -2.55 + z);
    cyl(0.055, 0.2, 0x5d7f86, -0.08, 0.88, -2.6, { top: 0.07 });
    for (let i = 0; i < 6; i++) { const a = i * 1.05; cyl(0.006, 0.22, 0x4d6444, -0.08 + Math.cos(a) * 0.04, 1.06, -2.6 + Math.sin(a) * 0.04, { rz: -Math.cos(a) * 0.35 }); ball(0.05, i % 2 ? 0xb5483a : 0xe4dcc4, -0.08 + Math.cos(a) * 0.1, 1.18 + (i % 3) * 0.03, -2.6 + Math.sin(a) * 0.08); }
    cyl(0.035, 0.1, 0xe5ebe6, 0.14, 0.83, -2.5);
    // The visitor's chair, pulled close, with a coat over it.
    const c = group(-0.25, 0, -0.55, 0.95);
    box(0.5, 0.06, 0.5, 0x7a5a3e, 0, 0.46, 0, { in: c }); box(0.5, 0.5, 0.05, 0x7a5a3e, 0, 0.82, -0.25, { in: c });
    for (const x of [-0.22, 0.22]) { box(0.045, 0.46, 0.045, 0x5b412c, x, 0.23, 0.22, { in: c }); box(0.045, 1.05, 0.045, 0x5b412c, x, 0.52, -0.25, { in: c }); }
    box(0.42, 0.62, 0.09, 0x7e2a24, 0.02, 0.8, -0.3, { in: c, rz: 0.04 }); box(0.42, 0.24, 0.05, 0x7e2a24, 0.02, 1.0, -0.2, { in: c, rz: 0.04 });
    // Curtain round the next bed.
    cyl(0.015, 5, 0x8b9490, -2.35, 2.5, -0.4, { rx: Math.PI / 2 });
    for (let i = 0; i < 12; i++) cyl(0.09, 2.05, i % 2 ? 0x7b948d : 0x8ba39b, -2.35 + (i % 2 ? 0.045 : -0.045), 1.44, -2.6 + i * 0.15);
    box(1.2, 0.05, 0.3, 0xf4f1e2, 1.3, 3.22, -1.2, { glow: true });
    beam([[-2.5, 2.6, -3.1], [-1.0, 1.3, -3.1], [1.9, 0.75, -0.9], [0.2, 0.2, 0.6]], 0xffe6b4, 0.07);
    ambient(0xc6cdc8, 0x4d5049, 0.6);
    spot(-4.4, 4.2, -6.4, 1.0, 0.5, -0.9, 0xffeec8, 130, 0.42, 0.3);
    bulb(1.3, 2.7, -1.2, 0xe9f2e6, 4);
    bulb(-1, 2.4, 3, 0xd9ddd0, 1.4);
  },

  courtroom() {
    look(0.35, 2.05, 6.6, 0, 1.55, -3, 46);
    floor(16, 20, planks(34, '#6b4c34', '#4a3323'));
    box(16, 0.1, 20, 0x8f8571, 0, 5.2, 0);
    box(16, 5.2, 0.1, 0xa69a82, 0, 2.6, -5.2);
    // Panelling behind the bench, columns, and the seal.
    box(5.4, 4.1, 0.14, 0x5b3d28, 0, 2.05, -5.08);
    for (let i = -2; i <= 2; i++) box(0.86, 2.0, 0.06, 0x6d4a31, i * 1.02, 2.75, -4.98);
    box(5.7, 0.2, 0.34, 0x4a3120, 0, 4.18, -5.02);
    for (const x of [-3.05, 3.05]) { cyl(0.24, 4.6, 0xb9ae97, x, 2.4, -4.85); box(0.66, 0.22, 0.6, 0xc6bba4, x, 0.11, -4.85); box(0.66, 0.24, 0.6, 0xc6bba4, x, 4.75, -4.85); }
    cyl(0.56, 0.08, 0xb8903f, 0, 3.5, -4.92, { rx: Math.PI / 2, seg: 48 }); cyl(0.44, 0.1, 0x3c4a52, 0, 3.5, -4.91, { rx: Math.PI / 2, seg: 48 });
    // Scales on the seal.
    box(0.03, 0.5, 0.02, 0xd9b765, 0, 3.48, -4.84); box(0.5, 0.03, 0.02, 0xd9b765, 0, 3.7, -4.84); box(0.24, 0.03, 0.02, 0xd9b765, 0, 3.23, -4.84);
    for (const x of [-0.23, 0.23]) { box(0.012, 0.16, 0.01, 0xd9b765, x, 3.62, -4.84); mesh(new T.CircleGeometry(0.1, 24, Math.PI, Math.PI), 0xd9b765, x, 3.54, -4.84); }
    // The bench.
    box(4.2, 0.36, 2.2, 0x573a26, 0, 0.18, -4.0);
    box(3.0, 1.45, 0.7, 0x6d4a31, 0, 0.98, -3.55); box(3.3, 0.1, 0.95, 0x4a3120, 0, 1.74, -3.55);
    for (let i = -1; i <= 1; i++) box(0.8, 0.85, 0.05, 0x7d573a, i * 0.94, 1.0, -3.18);
    box(0.9, 1.0, 0.16, 0x7e2a24, 0, 1.95, -4.5); cyl(0.449, 0.15, 0x7e2a24, 0, 2.45, -4.51, { rx: Math.PI / 2 });
    cyl(0.05, 0.16, 0x9a6b3f, 0.5, 1.86, -3.3, { rz: Math.PI / 2 }); cyl(0.018, 0.3, 0x9a6b3f, 0.66, 1.83, -3.24, { rz: Math.PI / 2, ry: 0.3 }); cyl(0.07, 0.03, 0x4a3120, 0.45, 1.8, -3.3);
    box(0.36, 0.06, 0.26, 0xe9e0c8, -0.45, 1.82, -3.4); box(0.05, 0.24, 0.05, 0xb8903f, -1.15, 1.9, -3.5); cyl(0.16, 0.13, 0x2f4a40, -1.15, 2.08, -3.5, { top: 0.1, rx: 0.15 });
    // Flags.
    for (const [x, c1] of [[-2.25, 0x8a2f27], [2.25, 0x34485a]]) {
      cyl(0.025, 3.0, 0xb8903f, x, 1.6, -4.4); ball(0.06, 0xd9b765, x, 3.14, -4.4);
      for (let i = 0; i < 4; i++) cyl(0.1, 1.45 - i * 0.12, c1, x + (i - 1) * 0.1 * Math.sign(-x), 2.3 - i * 0.05, -4.36 + (i % 2) * 0.06, { top: 0.04 });
    }
    // Witness stand.
    box(1.15, 1.15, 0.08, 0x6d4a31, 2.55, 0.6, -2.7); box(0.08, 1.15, 1.0, 0x6d4a31, 1.98, 0.6, -3.2); box(1.3, 0.07, 0.2, 0x4a3120, 2.55, 1.2, -2.7);
    box(0.5, 0.75, 0.08, 0x3a2219, 2.6, 1.15, -3.6); cyl(0.012, 0.3, 0x24201c, 2.35, 1.38, -2.7, { rz: -0.4 }); ball(0.035, 0x24201c, 2.41, 1.53, -2.7);
    // Jury box, twelve empty chairs.
    box(0.09, 0.95, 4.0, 0x6d4a31, -3.35, 0.48, -1.9); box(0.2, 0.07, 4.1, 0x4a3120, -3.35, 0.98, -1.9);
    for (let i = 0; i < 4; i++) box(0.04, 0.6, 0.78, 0x7d573a, -3.29, 0.5, -3.4 + i * 0.98);
    for (let r = 0; r < 2; r++) for (let i = 0; i < 6; i++) { box(0.12, 0.75, 0.46, 0x7e2a24, -4.4 - r * 0.8, 1.05 + r * 0.35, -3.6 + i * 0.66); box(0.45, 0.1, 0.46, 0x7e2a24, -4.15 - r * 0.8, 0.62 + r * 0.35, -3.6 + i * 0.66); }
    // Two tables.
    for (const x of [-1.65, 1.65]) {
      box(1.9, 0.07, 0.85, 0x5b3d28, x, 0.78, -0.5); box(1.75, 0.6, 0.05, 0x6d4a31, x, 0.48, -0.8);
      for (const s of [-0.85, 0.85]) box(0.08, 0.78, 0.7, 0x4a3120, x + s, 0.39, -0.5);
      for (const s of [-0.45, 0.45]) { box(0.48, 0.58, 0.06, 0x3a2219, x + s, 0.86, 0.55); box(0.48, 0.06, 0.46, 0x3a2219, x + s, 0.5, 0.32); for (const q of [-0.2, 0.2]) box(0.05, 0.6, 0.05, 0x2b1a13, x + s + q, 0.3, 0.55); }
      box(0.3, 0.02, 0.4, 0xe9e0c8, x - 0.35, 0.83, -0.45, { ry: 0.2 }); box(0.28, 0.02, 0.38, 0xd9cfb4, x + 0.1, 0.83, -0.5, { ry: -0.12 });
    }
    cyl(0.07, 0.2, 0xcfd9d6, 2.3, 0.92, -0.55, { top: 0.055 }); box(0.42, 0.3, 0.14, 0x4c2f1f, -2.25, 0.97, -0.55);
    // The rail and the public benches.
    for (const s of [-1, 1]) {
      box(3.6, 0.09, 0.16, 0x4a3120, s * 2.5, 1.0, 1.7);
      for (let i = 0; i < 12; i++) cyl(0.035, 0.92, 0x7d573a, s * (0.85 + i * 0.3), 0.5, 1.7);
      box(0.14, 1.12, 0.18, 0x4a3120, s * 0.68, 0.56, 1.7);
      for (const z of [3.1, 4.4]) { box(3.8, 0.62, 0.09, 0x5b3d28, s * 2.85, 0.8, z + 0.3); box(3.8, 0.08, 0.16, 0x4a3120, s * 2.85, 1.14, z + 0.3); box(0.09, 1.2, 0.62, 0x4a3120, s * 0.95, 0.6, z + 0.08); box(3.8, 0.07, 0.5, 0x5b3d28, s * 2.85, 0.46, z); }
    }
    // Tall windows on the left.
    cut([[-10, 0], [10, 0], [10, 5.2], [-10, 5.2]], [-2.1, 0.2, 2.5, 4.8].map((x) => hole(x, 1.6, 1.3, 3)), 0.2, 0xa69a82, -5.9, 0, 0, { ry: Math.PI / 2 });
    for (const x of [-2.1, 0.2, 2.5, 4.8]) { box(0.06, 3, 0.06, 0x4a3120, -5.8, 3.1, -x - 0.65); for (const y of [2.6, 3.6]) box(0.06, 0.06, 1.3, 0x4a3120, -5.8, y, -x - 0.65); }
    box(0.05, 5, 20, 0xe9dcb8, -6.8, 2.8, 0, { glow: true });
    box(0.1, 5.2, 20, 0xa69a82, 5.9, 2.6, 0);
    for (const x of [-1.6, 1.6]) { cyl(0.015, 1.1, 0x24201c, x, 4.65, -1.4); ball(0.24, 0xfff0cf, x, 4.0, -1.4, { glow: true }); bulb(x, 3.8, -1.4, 0xffe2b0, 5); }
    for (const z of [-0.75, -3.05, -5.35 + 0.2]) beam([[-5.7, 4.5, z + 0.5], [-5.7, 1.9, z - 0.5], [1.2, 0, z + 0.4], [2.6, 0, z + 1.6]], 0xffe0a0, 0.055);
    ambient(0xd2c6ae, 0x54422f, 1.15);
    spot(-14, 8.5, -3.2, 0.4, 0.3, -2.0, 0xffe6b8, 240, 0.42, 0.3);
    bulb(0, 3.6, 4.5, 0xe9d2a4, 7);
  },

  prison() {
    look(-0.15, 1.62, 3.0, 0.1, 1.16, -1.8, 58);
    floor(6, 10, null, 0x77756e);
    box(3.6, 0.1, 8, 0x7f7c74, 0, 2.75, 0);
    const bricks = planks(11, '#8d8a80', '#6b685f', false);
    box(0.1, 2.75, 8, 0xffffff, -1.75, 1.37, 0, { map: bricks }); box(0.1, 2.75, 8, 0xffffff, 1.75, 1.37, 0, { map: bricks });
    cut([[-1.8, 0], [1.8, 0], [1.8, 2.75], [-1.8, 2.75]], [hole(-0.45, 1.72, 0.95, 0.62)], 0.35, 0x8d8a80, 0, 0, -2.75);
    for (let y = 0.25; y < 2.75; y += 0.25) if (y < 1.7 || y > 2.4) box(3.5, 0.012, 0.012, 0x6b685f, 0, y, -2.4, { noInk: true });
    box(1.4, 1, 0.02, 0xe6ecea, 0.02, 2.05, -3.4, { glow: true });
    for (let i = 0; i < 6; i++) cyl(0.022, 0.64, 0x2b2927, -0.36 + i * 0.155, 2.03, -2.55);
    box(1.05, 0.05, 0.42, 0xa5a197, 0.02, 1.7, -2.55);
    // Two bunks on the left.
    for (const y of [0.5, 1.45]) {
      box(0.82, 0.06, 2.1, 0x4c5553, -1.26, y, -1.25); box(0.78, 0.13, 2.04, 0xc3bba6, -1.26, y + 0.1, -1.25); box(0.8, 0.12, 1.2, 0x5f6b66, -1.26, y + 0.13, -0.86);
      const p = ball(0.27, 0xdad3bf, -1.26, y + 0.23, -2.0); p.scale.set(1.1, 0.32, 0.65);
    }
    for (const x of [-0.86, -1.66]) for (const z of [-2.3, -0.2]) cyl(0.028, 1.95, 0x3b4341, x, 0.98, z);
    for (let i = 0; i < 4; i++) cyl(0.016, 0.42, 0x3b4341, -0.86, 0.72 + i * 0.2, -0.42, { rx: Math.PI / 2 });
    cyl(0.018, 0.75, 0x3b4341, -0.86, 1.02, -0.63);
    // Letters and photographs on the wall, a line of days.
    for (const [z, y, w, h, c, r] of [[-1.9, 1.62, 0.2, 0.27, 0xe9e0c8, 0.05], [-1.6, 1.68, 0.17, 0.13, 0xb8a27a, -0.06], [-1.58, 1.5, 0.15, 0.19, 0xe3d7ba, 0.03], [-1.3, 1.6, 0.22, 0.3, 0xe9e0c8, -0.04], [-1.02, 1.66, 0.16, 0.12, 0xc9a26a, 0.08]]) box(0.012, h, w, c, 1.69, y, z, { rx: r });
    for (let g = 0; g < 7; g++) { for (let i = 0; i < 4; i++) box(0.006, 0.1, 0.009, 0x3f3b36, 1.695, 2.12 - (g > 3 ? 0.15 : 0), -1.95 + (g % 4) * 0.2 + i * 0.03, { noInk: true, noCast: true }); box(0.006, 0.15, 0.009, 0x3f3b36, 1.694, 2.12 - (g > 3 ? 0.15 : 0), -1.905 + (g % 4) * 0.2, { rx: 1.0, noInk: true, noCast: true }); }
    // Desk, stool, a letter being written.
    box(0.62, 0.05, 1.15, 0x4c5553, 1.42, 0.78, -1.45); box(0.05, 0.36, 0.05, 0x3b4341, 1.2, 0.6, -0.95, { rz: 0.8 }); box(0.05, 0.36, 0.05, 0x3b4341, 1.2, 0.6, -1.95, { rz: 0.8 });
    cyl(0.18, 0.05, 0x4c5553, 0.86, 0.48, -1.4); cyl(0.035, 0.46, 0x3b4341, 0.86, 0.23, -1.4); cyl(0.14, 0.03, 0x3b4341, 0.86, 0.015, -1.4);
    box(0.24, 0.008, 0.32, 0xeee6d0, 1.32, 0.81, -1.35, { ry: 0.25 }); cyl(0.006, 0.16, 0xb58d35, 1.25, 0.825, -1.3, { rz: Math.PI / 2, ry: 0.7 }); box(0.2, 0.03, 0.12, 0xe3d7ba, 1.5, 0.82, -1.75, { ry: -0.2 }); cyl(0.045, 0.1, 0xb9c0bb, 1.55, 0.86, -1.05);
    // Steel sink and pan under the window.
    box(0.46, 0.16, 0.36, 0xaeb3ad, 0.95, 0.82, -2.22); box(0.46, 0.4, 0.06, 0xaeb3ad, 0.95, 1.05, -2.36); cyl(0.02, 0.12, 0xd2d5ce, 0.95, 0.99, -2.28);
    cyl(0.17, 0.4, 0xaeb3ad, 0.3, 0.2, -2.12, { top: 0.21 }); ring(0.18, 0.035, 0xc9ccc4, 0.3, 0.41, -2.1, { rx: Math.PI / 2 }); box(0.36, 0.5, 0.12, 0xaeb3ad, 0.3, 0.55, -2.34);
    // We look in through the door.
    for (let i = 0; i < 15; i++) { if (i > 4 && i < 10) continue; cyl(0.026, 2.75, 0x1d1c1b, -1.68 + i * 0.24, 1.37, 1.25); }
    for (const [x, w] of [[-1.18, 1.05], [1.2, 1.05]]) for (const y of [0.35, 1.3, 2.45]) box(w, 0.07, 0.07, 0x1d1c1b, x, y, 1.25);
    box(0.1, 0.3, 0.14, 0x3b3a37, 0.74, 1.3, 1.27); cyl(0.02, 0.05, 0xb8903f, 0.74, 1.3, 1.36, { rx: Math.PI / 2 });
    beam([[-0.42, 2.32, -2.4], [0.46, 1.75, -2.4], [1.1, 0, 0.5], [-0.4, 0, 0.7]], 0xf2ead0, 0.09);
    ambient(0xa7aaa4, 0x35332f, 0.7);
    spot(-1.0, 5.1, -6.6, 0.45, 0, -0.4, 0xfff1d2, 85, 0.24, 0.2);
    bulb(0.2, 2.3, 2.6, 0xe0c794, 3.2);
    bulb(0.4, 2.2, -0.9, 0xc9d2cc, 0.9);
  },

  yard() {
    look(-2.3, 1.7, 7.2, 0.5, 2.05, -5, 46);
    scene.background = new T.Color(0xb9b6a8);
    floor(60, 60, null, 0x8d8778);
    const w = planks(9, '#8a867a', '#6d695f', true);
    for (let i = -4; i < 5; i++) { box(5.96, 5.2, 0.4, 0xffffff, i * 6, 2.6, -13, { map: w }); }
    box(54, 0.22, 0.7, 0x6d695f, 0, 5.3, -13);
    for (let i = 0; i < 90; i++) ring(0.24, 0.012, 0x2b2927, -20 + i * 0.44, 5.68, -13, { ry: 1.2, noCast: true });
    // Watchtower.
    box(2.0, 6.4, 2.0, 0x7d786c, 4.4, 3.2, -11.7); box(3.0, 0.25, 3.0, 0x5c574d, 4.4, 6.45, -11.7);
    for (const [x, z] of [[-1.2, -1.2], [1.2, -1.2], [-1.2, 1.2], [1.2, 1.2]]) box(0.14, 1.5, 0.14, 0x4a463f, 4.4 + x, 7.25, -11.7 + z);
    box(2.6, 0.75, 0.08, 0x6d695f, 4.4, 6.9, -10.5); box(3.6, 0.2, 3.6, 0x3e3a34, 4.4, 8.1, -11.7);
    cyl(0.3, 0.5, 0x2b2927, 3.5, 7.45, -10.3, { rx: 1.2, top: 0.2 }); cyl(0.28, 0.04, 0xfff0c8, 3.5, 7.36, -10.04, { rx: 1.2, glow: true });
    // Cell block on the left.
    box(6, 7.5, 9, 0x8f8a7c, -9.6, 3.75, -7.5); box(6.4, 0.3, 9.4, 0x6d695f, -9.6, 7.6, -7.5);
    for (let r = 0; r < 3; r++) for (let i = 0; i < 6; i++) { box(0.1, 1.0, 0.6, 0x2b2f30, -6.58, 1.8 + r * 2.1, -11 + i * 1.45); for (let k = -1; k < 2; k++) box(0.04, 1.0, 0.03, 0x9a9586, -6.5, 1.8 + r * 2.1, -11 + i * 1.45 + k * 0.17); }
    // Chain-link fence with its wire.
    const F = group(1.2, 0, -3.4, -0.12);
    for (let i = -4; i < 5; i++) { cyl(0.05, 3.1, 0x4a4a46, i * 2.2, 1.55, 0, { in: F }); cyl(0.03, 0.5, 0x4a4a46, i * 2.2, 3.22, 0.16, { in: F, rx: 0.75 }); }
    for (const y of [0.08, 3.05]) cyl(0.03, 17.6, 0x4a4a46, 0, y, 0, { in: F, rz: Math.PI / 2 });
    for (let k = 0; k < 3; k++) cyl(0.012, 17.6, 0x2b2927, 0, 3.12 + k * 0.11, 0.08 + k * 0.11, { in: F, rz: Math.PI / 2, noInk: true });
    for (let i = -58; i < 58; i++) for (const s of [-1, 1]) { const m = box(0.012, 4.22, 0.008, 0x55544e, i * 0.152, 1.55, s * 0.01, { in: F, rz: s * Math.PI / 4, noInk: true, noCast: true }); m.material.clippingPlanes = [new T.Plane(new T.Vector3(0, -1, 0), 3.05), new T.Plane(new T.Vector3(0, 1, 0), 0)]; }
    // Weight bench, bleachers, a hoop.
    box(0.4, 0.09, 1.3, 0x7e2a24, -0.3, 0.5, 0.9, { ry: 0.5 }); for (const s of [-0.45, 0.45]) box(0.07, 0.48, 0.3, 0x2b2927, -0.3 + s * 0.47, 0.24, 0.9 + s * 0.88, { ry: 0.5 });
    const g = group(-0.58, 0, 0.38, 0.5); for (const s of [-0.34, 0.34]) cyl(0.03, 1.05, 0x2b2927, s, 0.52, 0, { in: g }); cyl(0.02, 1.7, 0xb7b0a4, 0, 1.06, 0, { in: g, rz: Math.PI / 2 }); for (const s of [-0.72, 0.72, -0.62, 0.62]) cyl(Math.abs(s) > 0.7 ? 0.17 : 0.23, 0.07, 0x2b2927, s, 1.06, 0, { in: g, rz: Math.PI / 2 });
    for (let i = 0; i < 4; i++) { box(4.2, 0.08, 0.42, 0x7a5a3e, 4.6, 0.42 + i * 0.36, -0.7 - i * 0.5, { ry: -0.12 }); for (const s of [-1.9, 0, 1.9]) box(0.07, 0.42 + i * 0.36, 0.07, 0x4a463f, 4.6 + s, 0.21 + i * 0.18, -0.7 - i * 0.5 + s * 0.12); }
    cyl(0.07, 3.6, 0x4a4a46, -4.6, 1.8, -4.2); box(1.3, 0.9, 0.06, 0xcfc7b2, -4.45, 3.4, -3.9, { ry: 0.5 }); ring(0.23, 0.02, 0x8a2f27, -4.28, 3.12, -3.6, { rx: Math.PI / 2 });
    ambient(0xc7c3b4, 0x5a5347, 0.95);
    spot(-13, 17, 9, 0.5, 0, -4, 0xffe9c0, 130, 0.65, 0.3);
  },

  church() {
    look(0, 1.85, 8.4, 0, 2.45, -4, 48);
    floor(14, 30, tiles(20, 43, '#6d675c', '#7c766a'));
    // Side walls with pointed windows, columns in front.
    const wins = [-9.5, -6.3, -3.1, 0.1, 3.3].map((x) => x);
    for (const s of [-1, 1]) {
      cut([[-14, 0], [14, 0], [14, 7], [-14, 7]], wins.map((z) => arch(s < 0 ? -z - 1.5 : z, 1.8, 1.5, 3.9)), 0.3, 0x9a917f, s < 0 ? -5.0 : 5.0, 0, 0, { ry: s < 0 ? Math.PI / 2 : -Math.PI / 2 });
    }
    for (const s of [-1, 1]) for (const z of wins) {
      // Stained glass: strips of colour behind lead.
      for (let r = 0; r < 6; r++) for (let c = 0; c < 3; c++) box(0.02, 0.64, 0.49, [0xc98b3c, 0x5c7f8e, 0xa8412f, 0xd9b765, 0x47695f, 0xd8cba4][(r * 2 + c * 3 + (z > 0 ? 1 : 0)) % 6], s * 5.03, 2.13 + r * 0.65, z + 0.25 + c * 0.5, { glow: true });
    }
    for (const s of [-1, 1]) for (const z of [-11, -7.8, -4.6, -1.4, 1.8, 5]) {
      cyl(0.24, 4.6, 0xb0a691, s * 3.35, 2.5, z); cyl(0.38, 0.35, 0x968c79, s * 3.35, 0.17, z); cyl(0.26, 0.4, 0xbfb59f, s * 3.35, 4.95, z, { top: 0.42 });
      ring(1.6, 0.13, 0xb0a691, s * 3.35, 5.1, z - 1.6, { ry: Math.PI / 2, arc: Math.PI });
    }
    // Vault ribs.
    for (const z of [-11, -7.8, -4.6, -1.4, 1.8, 5]) ring(3.35, 0.12, 0xb0a691, 0, 5.1, z, { arc: Math.PI });
    const vault = mesh(new T.CylinderGeometry(3.45, 3.45, 26, 40, 1, true, Math.PI / 2, Math.PI), 0x857c6b, 0, 5.1, -2, { rx: Math.PI / 2, both: true, noInk: true });
    vault.rotation.set(Math.PI / 2, 0, 0);
    // The end wall: a round window, the cross, the altar.
    box(12, 10, 0.2, 0x8c8371, 0, 5, -13);
    cyl(1.2, 0.08, 0x5a5142, 0, 6.3, -12.85, { rx: Math.PI / 2, seg: 48 });
    for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4 + Math.PI / 8; cyl(0.27, 0.06, [0xe0b45c, 0xb5483a, 0x6f97a5, 0xe6d7a8][i % 4], Math.cos(a) * 0.78, 6.3 + Math.sin(a) * 0.78, -12.78, { rx: Math.PI / 2, glow: true }); }
    cyl(0.33, 0.06, 0xf0dfae, 0, 6.3, -12.78, { rx: Math.PI / 2, glow: true });
    box(0.17, 2.3, 0.12, 0x4a3120, 0, 3.55, -12.6); box(1.25, 0.17, 0.12, 0x4a3120, 0, 4.0, -12.6);
    for (let i = 0; i < 3; i++) box(5.6 - i * 0.8, 0.18, 2.6 - i * 0.5, 0x968c79, 0, 0.09 + i * 0.18, -11.2);
    box(2.5, 1.0, 0.85, 0xc1b69e, 0, 1.04, -11.3); box(2.75, 0.1, 1.0, 0xe5dcc4, 0, 1.58, -11.3); box(0.8, 1.02, 0.02, 0x7e2a24, 0, 1.08, -10.84);
    const flame = (x, y, z, h) => { cyl(0.035, h, 0xefe6cd, x, y + h / 2, z); const f = ball(0.045, 0xffdf90, x, y + h + 0.07, z, { glow: true, noInk: true }); f.scale.y = 1.7; };
    for (const x of [-1.05, -0.75, 0.75, 1.05]) flame(x, 1.63, -11.3, 0.42);
    // Stand of candles for the dead, on the right of the aisle.
    for (let r = 0; r < 3; r++) { box(1.1, 0.05, 0.16, 0x3a3630, 2.35, 0.85 + r * 0.17, -5.6 - r * 0.2); for (let i = 0; i < 6; i++) if ((i * 5 + r * 3) % 4) flame(1.93 + i * 0.17, 0.88 + r * 0.17, -5.6 - r * 0.2, 0.1 + ((i + r) % 3) * 0.04); }
    for (const x of [1.88, 2.82]) box(0.05, 0.95, 0.4, 0x3a3630, x, 0.47, -5.75);
    bulb(2.35, 1.6, -5.2, 0xffc46a, 4, 7); bulb(0, 2.5, -10.2, 0xffcf80, 7, 9);
    // Pews and the runner.
    box(1.25, 0.012, 22, 0x7e2a24, 0, 0.01, -1, { noCast: true });
    for (const s of [-1, 1]) for (let i = 0; i < 9; i++) {
      const z = 6.4 - i * 1.35;
      if (s > 0 && z < -4.4) continue;
      box(2.1, 0.62, 0.07, 0x5b3d28, s * 1.95, 0.78, z + 0.24); box(2.1, 0.07, 0.13, 0x4a3120, s * 1.95, 1.12, z + 0.24); box(2.1, 0.06, 0.44, 0x6d4a31, s * 1.95, 0.46, z);
      for (const x of [0.88, 3.02]) { box(0.09, 1.08, 0.56, 0x4a3120, s * x, 0.54, z + 0.04); cyl(0.13, 0.095, 0x4a3120, s * x, 1.08, z + 0.2, { rz: Math.PI / 2 }); }
    }
    for (const z of wins.slice(1)) beam([[-4.9, 5.2, z + 0.4], [-4.9, 2.6, z + 1.3], [0.3, 0, z + 2.6], [1.8, 0, z + 1.4]], 0xffd98f, 0.05);
    ambient(0xb5aa94, 0x3a3128, 0.62);
    spot(-16, 13, -3, 0.5, 0, -1.2, 0xffe2a8, 120, 0.45, 0.35);
    bulb(0, 4.6, 5, 0xe3c793, 5, 14);
  },

  laundromat() {
    look(2.5, 1.7, 4.4, -0.55, 1.1, -1.8, 50);
    floor(12, 14, tiles(20, 23, '#7f8480', '#b3afa0'));
    box(12, 0.1, 14, 0xa8a698, 0, 3.0, 0);
    box(12, 3, 0.1, 0x9ba39c, 0, 1.5, -4.2);
    box(12, 0.12, 0.12, 0x7e2a24, 0, 2.35, -4.12);
    box(0.1, 3, 14, 0x9ba39c, -3.65, 1.5, 0); box(0.12, 0.12, 14, 0x7e2a24, -3.6, 2.35, 0);
    box(0.03, 0.62, 1.1, 0xe3d7ba, -3.57, 1.75, -1.4); for (let i = 0; i < 5; i++) box(0.02, 0.03, 0.8 - (i % 2) * 0.2, 0x4a463f, -3.55, 1.95 - i * 0.1, -1.4, { noInk: true });
    // Washers down the left, dryers across the back.
    const washer = (g, x) => {
      box(0.78, 1.02, 0.75, 0xd6d2c3, x, 0.51, 0, { in: g }); box(0.78, 0.2, 0.12, 0x7f8c88, x, 1.12, -0.3, { in: g });
      ring(0.25, 0.04, 0x8b9490, x, 0.52, 0.385, { in: g }); cyl(0.23, 0.02, 0x26313a, x, 0.52, 0.38, { in: g, rx: Math.PI / 2 });
      box(0.2, 0.07, 0.02, 0x3a3f3c, x - 0.2, 0.9, 0.385, { in: g }); cyl(0.035, 0.03, 0x3a3f3c, x + 0.22, 0.9, 0.385, { in: g, rx: Math.PI / 2 });
    };
    const L = group(-3.0, 0, 0, Math.PI / 2); for (let i = 0; i < 8; i++) washer(L, -2.6 + i * 0.84);
    for (let i = 0; i < 5; i++) {
      const x = -1.75 + i * 1.0;
      for (const y of [0.62, 1.62]) { box(0.96, 0.98, 0.75, 0xc9c5b6, x, y, -3.75); ring(0.33, 0.045, 0x8b9490, x, y, -3.36); cyl(0.31, 0.02, (i + (y > 1 ? 1 : 0)) % 3 ? 0x26313a : 0xc98b3c, x, y, -3.365, { rx: Math.PI / 2, glow: !((i + (y > 1 ? 1 : 0)) % 3) }); }
    }
    // Folding table, a basket, folded sheets.
    box(1.0, 0.06, 2.5, 0xd5ccbb, 0.75, 0.88, -1.0); for (const [x, z] of [[-0.42, -1.1], [0.42, -1.1], [-0.42, 1.1], [0.42, 1.1]]) cyl(0.025, 0.88, 0x8b9490, 0.75 + x, 0.44, -1.0 + z);
    for (let i = 0; i < 5; i++) box(0.5, 0.055, 0.42, [0xe9e4d3, 0x8fa6a8, 0xe9e4d3, 0xb5614f, 0xe9e4d3][i], 0.72, 0.94 + i * 0.06, -1.6, { ry: (i % 2) * 0.06 });
    box(0.6, 0.3, 0.42, 0xa9824e, 0.75, 1.06, -0.45, { ry: 0.15 }); const h = ball(0.25, 0xe9e4d3, 0.75, 1.2, -0.45); h.scale.set(1, 0.55, 0.7);
    box(0.34, 0.02, 0.24, 0xe9e0c8, 0.62, 0.92, -2.05, { ry: -0.3 });
    // Chairs in a row, a rolling cart.
    for (let i = 0; i < 4; i++) { const z = -2.7 + i * 0.62; box(0.48, 0.05, 0.5, 0xb5614f, 2.75, 0.46, z); box(0.06, 0.45, 0.5, 0xb5614f, 3.0, 0.78, z); cyl(0.02, 0.46, 0x8b9490, 2.58, 0.23, z - 0.2); cyl(0.02, 0.46, 0x8b9490, 2.58, 0.23, z + 0.2); }
    // The window on the street, and the candle on its sill.
    cut([[-7, 0], [7, 0], [7, 3], [-7, 3]], [hole(-3.4, 0.9, 3.4, 1.55)], 0.15, 0x9ba39c, 3.4, 0, 0, { ry: -Math.PI / 2 });
    box(0.03, 3, 8, 0x2b3540, 4.2, 1.5, -1.5, { glow: true });
    box(0.32, 0.06, 3.5, 0xc9c5b6, 3.3, 0.9, -1.7); cyl(0.05, 0.16, 0xefe6cd, 3.26, 1.01, -2.6); const f = ball(0.04, 0xffdf90, 3.26, 1.16, -2.6, { glow: true, noInk: true }); f.scale.y = 1.8; bulb(3.1, 1.25, -2.6, 0xffc46a, 2.2, 4);
    for (const z of [-2.6, 0]) { box(0.16, 0.05, 2.0, 0xf2f1e4, -0.9, 2.9, z, { glow: true }); bulb(-0.9, 2.6, z, 0xe8f0e2, 5.5); }
    ambient(0xb8c0ba, 0x47453e, 0.7);
    spot(1.2, 2.85, 1.4, -0.6, 0, -1.6, 0xeef2e2, 16, 0.95, 0.6);
  },
};

const renderer = new T.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
renderer.setSize(W, H);
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = T.PCFShadowMap;
renderer.localClippingEnabled = true;
document.body.append(renderer.domElement);
const shot = () => { renderer.render(scene, camera); return renderer.domElement.toDataURL('image/png'); };

window.names = Object.keys(ROOMS);
/** The lit picture, then one flat colour per object, then which way each surface faces. */
window.draw = (name) => {
  scene = new T.Scene();
  meshes = [];
  ROOMS[name]();
  const out = [shot()];
  const air = scene.children.filter((m) => m.userData.air);
  for (const m of air) m.visible = false;
  const back = scene.background;
  scene.background = new T.Color(0);
  const line = meshes.filter((m) => !m.userData.noInk || m.geometry.type === 'CylinderGeometry' && m.geometry.parameters.openEnded);
  for (const m of meshes) if (!line.includes(m)) m.visible = false;
  line.forEach((m, i) => { m.material = new T.MeshBasicMaterial({ side: m.material.side }); const k = (i * 7919 + 1) % 16777215; m.material.color.setRGB((k >> 16) / 255, ((k >> 8) & 255) / 255, (k & 255) / 255, T.SRGBColorSpace); });
  out.push(shot());
  for (const m of line) m.material = new T.MeshNormalMaterial({ side: m.material.side });
  out.push(shot());
  scene.background = back;
  return out;
};
window.ready = true;
