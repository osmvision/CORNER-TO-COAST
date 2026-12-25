// What makes a box with a picture on it a place: cornices and parapets, things on roofs, things on the
// pavement, tubes and bulbs. Used by the nine corners and by the buildings a player walks into.
import * as THREE from 'three';
import { personGeometry, propGeometry } from '/js/brick.js';

/** The paint of the cars of 1980. */
export const PAINTS = [0xb8463a, 0x4f7f9c, 0xe6dfcc, 0x5f7a4c, 0xc98a3a, 0x7a5236, 0x9aa3a8, 0x3d4a63];
export const FRUIT = [0xe23b26, 0xf5a81f, 0x6fb03a, 0xee7a1f, 0x8a3f86, 0xf2cf3a, 0x3f8f4a];
const CLOTH = [0xf2ead8, 0xd8412f, 0x3f7fc0, 0xf0b63a, 0xf2ead8, 0x57a07a, 0xe07aa0];
const IRON = 0x2b2730;
const AMBER = 0xffa040;

/** The tools of one lot: everything is said from its middle, `x`, `z`, standing on `y`. */
export function lot(kit, x, y, z) {
  const w = kit.walls;
  const night = w.night;
  const lit = w.shine;
  const k = {
    kit, x, y, z, night,
    box: (bw, h, d, c, dx, dy, dz, on, turn) => kit.box(bw, h, d, c, x + dx, y + dy, z + dz, on, turn),
    post: (r1, r2, h, c, dx, dy, dz, on, n) => kit.post(r1, r2, h, c, x + dx, y + dy, z + dz, on, n),
    ball: (r, c, dx, dy, dz, on) => kit.add(new THREE.SphereGeometry(r, 9, 6), c, x + dx, y + dy, z + dz, on),
    beam: (a, b, r, c, on) => kit.beam([x + a[0], y + a[1], z + a[2]], [x + b[0], y + b[1], z + b[2]], r, c, on),
    prop: (name, dx, dz, turn, scale, tint, dy = 0) => kit.prop(name, x + dx, y + dy, z + dz, turn, scale, tint),
    wall: (bw, h, d, dx, dy, dz, faces) => w.box(bw, h, d, x + dx, y + dy, z + dz, faces),
    stone: (bw, h, d, dx, dy, dz, tint = 0xcfc3b4) => w.box(bw, h, d, x + dx, y + dy, z + dz, { front: 'm_concrete', top: 'm_concrete', tint }),
    /** Light on the ground, or on whatever lies at `dy`. */
    pool: (dx, dz, bw, d, c, power = 0.5, dy = 0.16) => night && w.light(x + dx, y + dy, z + dz, bw, d, c, power),
    /** Light in the air, facing the street. */
    halo: (dx, dy, dz, bw, h, c, power = 0.4) => night && w.light(x + dx, y + dy, z + dz, bw, h, c, power, true),
    neon: (name, bw, dx, dy, dz, power) => lit.neon(name, bw, x + dx, y + dy, z + dz, power),
    spark: (dx, dy, dz, size, c, kind, phase) => lit.spark(x + dx, y + dy, z + dz, size, c, kind, phase),
    mirror: (name, bw, dx, dz, far, power, from) => lit.mirror(name, bw, x + dx, y + 0.13, z + dz, far, power, from),
    car: (i, dx, dz, turn = 0) => k.shown('sedan', dx, 0, dz, turn, 1.1, 1.05, PAINTS[i % PAINTS.length]),
  };

  /** A car under the lamps of its own place: lit from the street, whatever the hour. */
  k.shown = (name, dx, dy, dz, turn, scale = 1, power = 1, warm = 0xfff0d8) => {
    const geo = propGeometry(name).clone().scale(scale, scale, scale).rotateY(turn).translate(x + dx, y + dy, z + dz);
    const [c, n] = [geo.attributes.color, geo.attributes.normal];
    const tone = new THREE.Color(warm);
    for (let i = 0; i < c.count; i++) {
      const s = power * (0.34 + 0.62 * Math.max(0, n.getZ(i)) + 0.5 * Math.max(0, n.getY(i)) + 0.12 * Math.abs(n.getX(i)));
      c.setXYZ(i, c.getX(i) * tone.r * s, c.getY(i) * tone.g * s, c.getZ(i) * tone.b * s);
    }
    kit.heaps[night ? 1 : 0].push(geo);
  };

  /**
   * A building with a roof you could stand on: its cornice stands out, a parapet runs around the tar,
   * and its windows shine in the wet pavement. `dz` is where its front stands.
   */
  k.house = (name, bw, d, dx, dz, { dy = 0, tint = 0xffffff, wet = 0.34, crown = 1.5, top: tar = 'roof4', ...more } = {}) => {
    const mid = dz - d / 2;
    const h = w.house(name, bw, d, x + dx, y + dy, z + mid, { tint, top: tar, ...more });
    const top = dy + h;
    if (crown) {
      w.box(bw + 0.7, crown, 1.3, x + dx, y + top - crown + 0.7, z + dz + 0.35, { front: name, side: 'm_concrete', back: 'm_concrete', top: 'm_concrete', cut: [0, 1 - crown / h, 1, 1], tint: 0xffffff, roof: 0.85 });
    }
    for (const s of [-1, 1]) w.box(0.8, 1.2, d, x + dx + s * (bw / 2 - 0.4), y + top, z + mid, { front: 'm_concrete', top: 'm_concrete', tint: 0xb5a39c });
    w.box(bw, 1.5, 0.8, x + dx, y + top, z + dz - d + 0.4, { front: 'm_concrete', top: 'm_concrete', tint: 0xa8968f });
    if (wet) k.mirror(name, bw, dx, dz + 0.1, 9, wet);
    return top;
  };
  /** A sign over a shop, thick, with its light on the wall and on the pavement. */
  k.sign = (name, bw, dx, dy, dz) => w.sign(name, bw, x + dx, y + dy, z + dz);
  k.awning = (name, bw, dx, dy, dz, out = 4, drop = 1.7) => w.awning(name, bw, out, drop, x + dx, y + dy, z + dz);
  /** Neon on a roof: a dark board on legs, so that the tubes are read against it and not against the city. */
  k.roofNeon = (name, bw, dx, dy, dz, c, power = 1) => {
    const h = lit.neon(name, bw, x + dx, y + dy + 1, z + dz, power);
    if (name === 'n_star') kit.add(new THREE.CylinderGeometry(bw * 0.5, bw * 0.5, 0.3, 24).rotateX(Math.PI / 2), 0x120e18, x + dx, y + dy + 1 + h * 0.482, z + dz - 0.4, true);
    else k.box(bw * 0.99, h * 0.97, 0.3, 0x120e18, dx, dy + 1, dz - 0.4, true);
    for (const s of [-0.3, 0.3]) {
      k.box(0.4, 1.4, 0.4, IRON, dx + bw * s, dy, dz - 0.5);
      k.beam([dx + bw * s, dy + h * 0.7, dz - 0.5], [dx + bw * s, dy, dz - 3.4], 0.14, IRON);
    }
    k.halo(dx, dy + 1 + h / 2, dz - 0.7, bw * 2, h * 2.6, c, 0.5);
    k.pool(dx, dz + 0.8, bw * 1.2, 9, c, 0.5, dy + 0.1 - 0);
    return h;
  };
  /** A row of bulbs from one point to another; they chase each other when `chase`. */
  k.bulbs = (a, b, n, c = 0xffd98a, size = 0.75, chase = 1, start = 0) => {
    for (let i = 0; i < n; i++) {
      const u = n > 1 ? i / (n - 1) : 0;
      k.spark(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u, size, c, chase, (start + i) / 3);
    }
  };
  /** Bulbs on a slack wire. */
  k.garland = (a, b, n, sag = 1.6, c = 0xffc46a) => {
    let last = a;
    for (let i = 1; i <= n; i++) {
      const u = i / n;
      const p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u - Math.sin(u * Math.PI) * sag, a[2] + (b[2] - a[2]) * u];
      k.beam(last, p, 0.07, IRON);
      if (i < n) k.spark(p[0], p[1] - 0.3, p[2], 0.8, c);
      last = p;
    }
  };

  // On the roofs.
  k.tank = (dx, dy, dz, s = 1) => {
    for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) k.box(0.35, 3 * s, 0.35, IRON, dx + a * 1.5 * s, dy, dz + b * 1.5 * s);
    k.box(4.2 * s, 0.35, 4.2 * s, IRON, dx, dy + 2.9 * s, dz);
    k.post(2.3 * s, 2.15 * s, 4.4 * s, 0x8f5a38, dx, dy + 3.2 * s, dz, false, 12);
    for (const u of [0.8, 2.2, 3.6]) k.post(2.36 * s, 2.36 * s, 0.22, 0x4a2f22, dx, dy + (3.2 + u) * s, dz, false, 12);
    k.post(2.6 * s, 0.1, 1.7 * s, 0x5d4a4a, dx, dy + 7.6 * s, dz, false, 12);
  };
  /** Where the stairs come up, the door open on the light. */
  k.hut = (dx, dy, dz) => {
    w.box(3.6, 3.8, 3.4, x + dx, y + dy, z + dz, { front: 'side', side: 'side', top: 'm_concrete', cut: [0, 0, 0.2, 0.3], tint: 0xffffff });
    k.box(1.5, 2.8, 0.12, 0xffa04a, dx, dy, dz + 1.75, true);
    k.pool(dx, dz + 3.4, 5, 5, AMBER, 0.55, dy + 0.12);
  };
  k.fan = (dx, dy, dz, s = 1) => {
    k.box(2.6 * s, 1.7 * s, 2.2 * s, 0xb9b6bd, dx, dy, dz);
    k.post(0.85 * s, 0.85 * s, 0.25, 0x3a3640, dx, dy + 1.7 * s, dz, false, 10);
  };
  k.aerial = (dx, dy, dz, turn = 0.3) => {
    k.box(0.22, 5.4, 0.22, 0xa9a5b0, dx, dy, dz);
    for (const [u, len] of [[5.2, 3.4], [4.4, 2.8], [3.6, 2.2]]) k.box(len, 0.2, 0.2, 0xa9a5b0, dx, dy + u, dz, false, turn);
  };
  /** Somebody's washing. */
  k.line = (x0, x1, dy, dz, seed = 0) => {
    for (const e of [x0, x1]) k.box(0.28, 4, 0.28, IRON, e, dy, dz);
    k.box(x1 - x0, 0.1, 0.1, 0xd8d2c8, (x0 + x1) / 2, dy + 3.8, dz);
    let at = x0 + 0.5;
    for (let i = seed; at < x1 - 1; i++) {
      const bw = [1.7, 1.2, 2.1, 1.1][i % 4];
      if (at + bw > x1 - 0.3) break;
      const h = [2.5, 1.7, 2.8, 2][i % 4];
      k.box(bw, h, 0.12, CLOTH[(i * 3) % CLOTH.length], at + bw / 2, dy + 3.8 - h, dz + (i % 2 ? 0.1 : -0.1));
      at += bw + 0.35;
    }
  };
  /** A loft for pigeons, with some of them out. */
  k.coop = (dx, dy, dz) => {
    k.box(5.4, 2.6, 2.8, 0x6d8f86, dx, dy + 0.7, dz);
    k.box(4.8, 1.5, 0.1, 0x231d26, dx, dy + 1.3, dz + 1.42);
    for (let i = 0; i < 6; i++) k.box(0.14, 1.5, 0.12, 0xc9d6cf, dx - 2.2 + i * 0.88, dy + 1.3, dz + 1.48);
    k.box(6, 0.3, 3.6, 0x8a3b2c, dx, dy + 3.3, dz);
    [[-2.2, 3.6, 0.6], [-1, 3.6, 1.2], [1.4, 3.6, 0.9], [3.6, 0, 1.6], [4.4, 0, 0.6]].forEach(([a, b, c], i) => {
      k.box(0.7, 0.5, 0.45, i % 2 ? 0xe9e5ee : 0x9aa0b4, dx + a, dy + b, dz + c, false, i);
    });
  };

  // On the pavement.
  k.fruit = (dx, dz, bw, rows = 3) => {
    for (let r = 0; r < rows; r++) {
      const n = Math.max(1, Math.round(bw / 2.3));
      k.box(bw, 0.9 + (rows - r) * 0.75, 1.5, 0x5f3d26, dx, 0, dz + r * 1.4);
      for (let i = 0; i < n; i++) {
        k.box(bw / n - 0.3, 0.55, 1.15, FRUIT[(i + r * 3) % FRUIT.length], dx - bw / 2 + (bw / n) * (i + 0.5), 0.9 + (rows - r) * 0.75, dz + r * 1.4);
      }
    }
  };
  k.phone = (dx, dz) => {
    k.box(2.3, 5.6, 2.1, 0x26415e, dx, 0, dz);
    k.box(1.7, 3.4, 0.14, 0xbfe6ff, dx, 1.7, dz + 1.05, true);
    k.box(0.8, 1.3, 0.3, 0x23202a, dx, 2.6, dz + 1.15);
    k.box(2.5, 0.9, 2.3, 0xeef6ff, dx, 5.6, dz, true);
    k.halo(dx, 4, dz + 1.3, 8, 10, 0x7cc4ff, 0.3);
    k.pool(dx, dz + 2.6, 7, 6, 0x7cc4ff, 0.4);
  };
  k.tyres = (dx, dz, n = 3) => {
    for (let i = 0; i < n; i++) kit.add(new THREE.TorusGeometry(0.85, 0.36, 5, 10).rotateX(Math.PI / 2), 0x25222b, x + dx + (i % 2) * 0.15, y + 0.36 + i * 0.7, z + dz);
  };
  k.drum = (dx, dz, c = 0x3f6f8f) => {
    k.post(0.8, 0.8, 2, c, dx, 0, dz, false, 9);
    for (const u of [0.55, 1.3]) k.post(0.86, 0.86, 0.14, IRON, dx, u, dz, false, 9);
  };
  k.fire = (dx, dz) => {
    k.post(1, 1, 2, 0x5a3426, dx, 0, dz, false, 9);
    k.post(0.86, 0.86, 0.1, 0xffd27a, dx, 2, dz, true, 9);
    [[0, 2.6, 1.5, 0xff7a1a], [0.25, 3.5, 1.15, 0xff9a2a], [-0.2, 4.4, 0.7, 0xffc24a], [0, 2.7, 0.8, 0xfff0b0]].forEach(([a, b, s, c], i) => k.spark(dx + a, b, dz + 0.2, s, c, 2, i * 2.1));
    k.pool(dx, dz, 26, 22, 0xff6a1e, 0.85);
    k.halo(dx, 3.4, dz + 0.4, 13, 13, 0xff7a2a, 0.5);
  };
  /** A sodium lamp on a pole, its arm over the pavement. */
  k.lamp = (dx, dz, h = 9, side = 1, c = 0xffa53a) => {
    k.post(0.24, 0.16, h, IRON, dx, 0, dz, false, 6);
    k.box(2.6, 0.25, 0.25, IRON, dx + side * 1.2, h, dz);
    k.box(1.3, 0.35, 0.7, 0xffe0a0, dx + side * 2.2, h - 0.25, dz, true);
    k.spark(dx + side * 2.2, h - 0.2, dz, 1.6, c);
    k.pool(dx + side * 2.2, dz + 0.4, 15, 13, c, 0.6);
  };
  /** A hydrant somebody opened: the arc, the splash, the wet street under it. */
  k.hydrant = (dx, dz, way = 1) => {
    k.prop('firehydrant', dx, dz, 0, 1.25);
    for (let i = 0; i < 36; i++) {
      const u = Math.floor(i / 3) / 11;
      const fan = ((i % 3) - 1) * u * 1.5;
      k.spark(dx + way * (0.7 + u * 6.6), 1.4 + u * 4.6 - u * u * 5.7, dz + 0.3 + fan, 0.42 + u * 0.5, 0x24465e, 2, i * 1.7);
    }
    k.pool(dx + way * 7, dz + 1, 9, 6, 0x5fa8d8, 0.35);
  };
  k.boombox = (dx, dy, dz, s = 1) => {
    k.box(3.2 * s, 1.7 * s, 0.8 * s, 0xd9d4ca, dx, dy, dz);
    for (const e of [-1, 1]) k.box(1.1 * s, 1.1 * s, 0.1, 0x1c1822, dx + e * 0.95 * s, dy + 0.25 * s, dz + 0.42 * s);
    k.box(0.7 * s, 0.35 * s, 0.1, 0xffb52e, dx, dy + 1.1 * s, dz + 0.42 * s, true);
    k.box(2.2 * s, 0.18, 0.2, 0x1c1822, dx, dy + 2.05 * s, dz);
  };
  /** Somebody who stays there: standing, sitting, or upside down on one hand. */
  k.person = (n, dx, dz, { turn = 0, dy = 0, pose = 'stand' } = {}) => {
    const geo = personGeometry(n % 6).clone();
    if (pose === 'sit') geo.translate(0, -0.75, 0);
    if (pose === 'spin') geo.rotateZ(2.5).translate(0, 2.9, 0);
    geo.rotateY(turn);
    geo.translate(x + dx, y + dy, z + dz);
    kit.heaps[0].push(geo);
    if (pose === 'sit') k.box(0.75, 0.45, 1.3, 0x2a2a33, dx + Math.sin(turn) * 0.6, dy + 0.35, dz + Math.cos(turn) * 0.6, false, turn);
  };
  k.cans = (dx, dz) => {
    for (const [a, b] of [[0, 0], [1.5, 0.3]]) { k.post(0.55, 0.65, 1.5, 0x8d8f99, dx + a, 0, dz + b); k.post(0.72, 0.72, 0.16, 0xb5b7c0, dx + a, 1.5, dz + b); }
  };
  k.pallet = (dx, dz, c = 0xa9774a, h = 3) => {
    k.box(3.2, 0.4, 2.8, 0x6d4a30, dx, 0, dz);
    k.box(1.5, h * 0.55, 1.3, c, dx - 0.75, 0.4, dz + 0.6);
    k.box(1.5, h * 0.5, 1.3, 0xbf8f5c, dx + 0.75, 0.4, dz + 0.6);
    k.box(3, h, 1.3, 0xb0804e, dx, 0.4, dz - 0.7);
  };
  return k;
}
