// What fills the blocks between the places of the game: houses wall to wall, courtyards, parks, ball
// courts, car parks, churches, housing blocks and towers, each city in its own stone. And the line
// that runs over the streets on its iron legs.
import * as THREE from 'three';
import { UNIT, Walls, sizeOf } from '/js/brick.js';
import { PAINTS } from '/js/places.js';

/** Half of a block, up to its kerb. */
const R = 19;
const Y = 1.2;

/**
 * The build of a city: [front, how often], the paint of its walls, its roofs, the edge around them, and
 * how often a block is something else than houses.
 */
const STYLES = {
  brick: {
    houses: { brown1: 5, brown3: 4, f_low: 2, store: 3, f_ware: 2, f_tan: 5, f_tene: 6, f_mans: 4, f_pale: 3, f_loft: 2, f_stone: 2, f_tower: 1, t_step: 2 },
    paint: [0xffffff, 0xffe6d6, 0xf2d8d0, 0xe8dcea, 0xffeedd], side: ['t_sidebrick', 'side'], roofs: ['roof0', 'roof1', 'roof2', 'roof3', 'r_gravel', 'r_deck'], rim: 0xc9ab98,
    towers: ['t_step', 'f_tower', 'f_stone'], kinds: { rows: 5, ring: 4, court: 1.1, park: 1.1, lot: 0.9, flats: 1.2, church: 0.8, dirt: 0.6, works: 0.7 },
  },
  steel: {
    houses: { f_low: 3, store: 3, f_ware: 2, brown1: 1, f_tan: 3, f_pale: 4, f_loft: 4, f_mans: 1, t_slab: 1, f_stone: 3, t_glass: 3, t_step: 2 },
    paint: [0xffffff, 0xe6ecf6, 0xfff0dc, 0xdfe2ea], side: ['t_side', 'side', 't_sidebrick'], roofs: ['r_gravel', 'roof1', 'roof3', 'r_gravel', 'r_deck'], rim: 0xb9b8bd,
    towers: ['t_glass', 't_glass', 't_step', 't_slab'], kinds: { rows: 5, ring: 3, court: 0.6, park: 1.3, lot: 1.8, flats: 0.5, church: 0.5, dirt: 0.4, works: 0.8 },
  },
  stucco: {
    houses: { t_stucco: 6, t_dingbat: 5, store: 1, t_deco: 6, f_pale: 1, t_slab: 3, t_glass: 1 },
    paint: [0xffc9b8, 0xffe4b4, 0xb8ead8, 0xe6c8f0, 0xfff4e4, 0xffb8c4, 0xbcdcf4], side: ['t_side'], roofs: ['r_tile', 'r_gravel', 'r_gravel', 'r_deck'], rim: 0xf4e2cc,
    towers: ['t_slab', 't_glass', 't_slab'], kinds: { rows: 5, ring: 2, court: 0.6, park: 1, lot: 1.2, pool: 2.2, church: 0.6, homes: 1 },
  },
  adobe: {
    houses: { t_adobe: 6, t_pueblo: 6, t_stucco: 4, t_dingbat: 2, t_deco: 2.5, t_slab: 2, t_glass: 1.4, store: 1 },
    paint: [0xffffff, 0xffdcb8, 0xffc49c, 0xf6e4d0, 0xffeedc, 0xf0c0a8], side: ['t_side'], sideTint: 0xf0a878, lawn: 0xe8c894, roofs: ['r_gravel', 'r_gravel', 'r_tile'], roofTint: 0xf0c8a0, rim: 0xe0a47c,
    towers: ['t_slab', 't_glass'], kinds: { rows: 4, ring: 1, court: 0.3, park: 0.5, lot: 1.4, pool: 1.2, church: 1, dirt: 1.6, homes: 1.6 },
  },
  creole: {
    houses: { t_creole: 8, t_stucco: 3, brown3: 2, f_low: 2, f_mans: 2, f_stone: 1, t_slab: 1 },
    paint: [0xffd8c0, 0xffecc4, 0xc8e4d4, 0xf0c8d0, 0xfff4e4, 0xd0dcf0], side: ['t_side', 't_sidebrick'], roofs: ['r_gravel', 'roof1', 'r_deck'], rim: 0xdcc8b4,
    towers: ['f_stone', 't_slab'], kinds: { rows: 4, ring: 5, park: 1.4, church: 1.2, lot: 0.7, court: 0.5, homes: 0.8 },
  },
};
STYLES.snow = { ...STYLES.brick, roofs: ['r_snow'], rim: 0xeef2fa, snow: true, kinds: { ...STYLES.brick.kinds, homes: 1, works: 1.2 } };

const cache = new Map();
const once = (name, make) => { if (!cache.has(name)) cache.set(name, make()); return cache.get(name); };
/** Several simple shapes as one, coloured, ready to be stood anywhere. */
function shape(parts) {
  const list = parts.map(([g, c]) => [g.index ? g.toNonIndexed() : g, new THREE.Color(c)]);
  const geo = new THREE.BufferGeometry();
  for (const name of ['position', 'normal']) geo.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list.flatMap(([g]) => [...g.attributes[name].array])), 3));
  geo.setAttribute('color', new THREE.BufferAttribute(new Float32Array(list.flatMap(([g, c]) => Array.from({ length: g.attributes.position.count }, () => c.toArray()).flat())), 3));
  return geo;
}
/** A roof with two slopes, `w` along x, or the end of one. */
export function gable(w, h, d) {
  const [a, b] = [w / 2, d / 2];
  const p = [[-a, 0, b], [a, 0, b], [a, h, 0], [-a, 0, b], [a, h, 0], [-a, h, 0], [a, 0, -b], [-a, 0, -b], [-a, h, 0], [a, 0, -b], [-a, h, 0], [a, h, 0], [a, 0, b], [a, 0, -b], [a, h, 0], [-a, 0, -b], [-a, 0, b], [-a, h, 0]];
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p.flat()), 3));
  geo.computeVertexNormals();
  return geo;
}

const TREES = {
  /** A trunk that leans, and a crown of leaves that bend under their own weight. */
  palm: () => {
    const parts = [];
    let [x, y] = [0, 0];
    for (let i = 0; i < 4; i++) {
      parts.push([new THREE.CylinderGeometry(0.42 - i * 0.05, 0.5 - i * 0.05, 4.1, 5, 1, true).rotateZ(-0.05 * i).translate(x, y + 2, 0), i % 2 ? 0x8a6a48 : 0x7a5c3c]);
      x += 0.12 * i; y += 3.9;
    }
    for (let i = 0; i < 9; i++) {
      const t = (i / 9) * Math.PI * 2;
      const lift = i % 2 ? 0.5 : 1.5;
      const line = [[0, y, 0.25], [2.6, y + lift, 0.95], [5, y + lift * 0.4, 0.8], [6.6, y - 2.6 + lift * 0.5, 0.1]];
      const p = [];
      for (let s = 0; s < 3; s++) {
        const [[r0, h0, w0], [r1, h1, w1]] = [line[s], line[s + 1]];
        const at = (r, h, w) => [x + Math.cos(t) * r - Math.sin(t) * w, h, Math.sin(t) * r + Math.cos(t) * w];
        p.push(...at(r0, h0, w0), ...at(r1, h1, w1), ...at(r1, h1, -w1), ...at(r0, h0, w0), ...at(r1, h1, -w1), ...at(r0, h0, -w0));
      }
      const leaf = new THREE.BufferGeometry();
      leaf.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
      leaf.computeVertexNormals();
      parts.push([leaf, i % 2 ? 0x5fa050 : 0x3f8048]);
    }
    return shape(parts);
  },
  pine: (snow) => shape([
    [new THREE.CylinderGeometry(0.4, 0.5, 2.4, 5).translate(0, 1.2, 0), 0x5a4030],
    ...[[3.6, 5, 4.4], [2.9, 4.6, 7.4], [2, 4.4, 10.2]].map(([r, h, y], i) => [new THREE.ConeGeometry(r, h, 7).rotateY(i).translate(0, y, 0), snow ? [0x9ab4b8, 0xc4d4da, 0xeaf2f6][i] : [0x24523a, 0x2f6646, 0x3d7a52][i]]),
  ]),
  cactus: () => shape([
    [new THREE.CylinderGeometry(0.8, 0.95, 9, 7).translate(0, 4.5, 0), 0x5d8f4a], [new THREE.SphereGeometry(0.8, 7, 4).translate(0, 9, 0), 0x6da058],
    ...[[1, 4], [-1, 5.4]].flatMap(([s, y]) => [[new THREE.BoxGeometry(2.6, 1, 1).translate(s * 1.5, y, 0), 0x558544], [new THREE.CylinderGeometry(0.5, 0.55, 3.4, 6).translate(s * 2.6, y + 1.6, 0), 0x5d8f4a]]),
  ]),
};

/** A barrel on four legs, as every roof over six floors has one. */
const tank = () => shape([
  [new THREE.CylinderGeometry(2.5, 2.6, 4.6, 9, 1, true).translate(0, 5.3, 0), 0x8a5a3e],
  ...[4.4].map((y) => [new THREE.CylinderGeometry(2.72, 2.72, 0.35, 10, 1, true).translate(0, y, 0), 0x3a2c2c]),
  [new THREE.CylinderGeometry(0.1, 3, 2, 10, 1, true).translate(0, 8.6, 0), 0x5a3e36],
  ...[[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, b]) => [new THREE.CylinderGeometry(0.22, 0.22, 2.8, 3, 1, true).translate(a * 1.6, 1.4, b * 1.6), 0x3a3034]),
]);

/** A parked car: from up here a body, a cabin with dark glass and four lamps are a car. White, for the paint. */
const parked = () => {
  const glass = new THREE.CylinderGeometry(1.35, 1.95, 1.05, 4, 1, true).rotateY(Math.PI / 4).scale(0.86, 1, 1.35).translate(0, 1.92, -0.2);
  const roof = new THREE.PlaneGeometry(1.64, 2.56).rotateX(-Math.PI / 2).translate(0, 2.45, -0.2);
  return shape([
    [new THREE.BoxGeometry(2.7, 1.05, 6.6).translate(0, 0.9, 0), 0xffffff], [glass, 0x2c3440], [roof, 0xf4f4f4],
    [new THREE.BoxGeometry(2.2, 0.3, 0.1).translate(0, 1.05, 3.33), 0xfff0c0], [new THREE.BoxGeometry(2.4, 0.26, 0.1).translate(0, 1.05, -3.33), 0xc02018],
    ...[-2.1, 2.1].map((z) => [new THREE.BoxGeometry(2.8, 0.85, 1.15).translate(0, 0.42, z), 0x17161c]),
  ]);
};
/** What stands in an alley. */
const skip = () => shape([
  [new THREE.BoxGeometry(4, 2.1, 2.4).translate(0, 1.2, 0), 0x2f6a4c], [new THREE.BoxGeometry(4.2, 0.24, 1.3).rotateX(0.2).translate(0, 2.4, 0.62), 0x23483a], [new THREE.BoxGeometry(4.2, 0.24, 1.3).rotateX(-0.2).translate(0, 2.4, -0.62), 0x1d3c30],
]);

/** The same trees for somebody who is far away. */
const FAR = {
  tree: (snow) => shape([[new THREE.IcosahedronGeometry(3, 0).scale(1, 0.9, 1).translate(0, 4.6, 0), snow ? 0xb8c8d0 : 0x4a7848], [new THREE.CylinderGeometry(0.3, 0.4, 2.4, 3, 1, true).translate(0, 1.2, 0), 0x5a4030]]),
  pine: (snow) => shape([[new THREE.ConeGeometry(3.4, 12, 5, 1, true).translate(0, 7, 0), snow ? 0xc4d4da : 0x2f6646]]),
  cactus: () => shape([[new THREE.CylinderGeometry(0.8, 0.9, 8, 4).translate(0, 4, 0), 0x5d8f4a], [new THREE.BoxGeometry(5, 1, 1).translate(0, 4.6, 0), 0x558544]]),
  palm: () => shape([[new THREE.CylinderGeometry(0.4, 0.5, 14, 3, 1, true).translate(0, 7, 0), 0x7a5c3c], ...[0, 1, 2].map((i) => [new THREE.CylinderGeometry(0.2, 5, 2.4, 3, 1, true).rotateY(i * 2.1).translate(0, 13.4, 0), i % 2 ? 0x5fa050 : 0x3f8048])]),
};

export class Town {
  /** `kind` of trees; `night` lights the lamps. */
  constructor(kit, { style = 'brick', trees = 'tree', snow = false } = {}, rand, night) {
    Object.assign(this, { kit, trees, snow, rand, night, s: STYLES[style] ?? STYLES.brick });
    this.shade = night ? 0.66 : 0.62;
    this.signs = true;
    this.glow = 1;
    /** The light that falls on every wall: the last sun, or the lamps. */
    this.sun = new THREE.Color(night ? 0xffe8e0 : 0xfff0d6).multiplyScalar(night ? 1.22 : 1.12);
  }

  /** How much of the evening's light the next blocks get, and whether their shops hang out signs. */
  dim(k, signs) {
    this.glow = Math.max(0.3, k) ** 1.5;
    this.sun = new THREE.Color(0xffe4e4).multiplyScalar(Math.max(0.5, k));
    this.signs = signs;
  }

  light(x, y, z, w, d, color, strength, up = false) { this.kit.walls.light(x, y, z, w, d, color, strength * this.glow, up); }

  pick(list) { return list[Math.floor(this.rand() * list.length)]; }

  weighed(odds) {
    const all = Object.entries(odds);
    let at = this.rand() * all.reduce((a, [, n]) => a + n, 0);
    return (all.find(([, n]) => (at -= n) < 0) ?? all[0])[0];
  }

  tree(x, z, scale = 0.8 + this.rand() * 0.45, y = Y) {
    if (this.far || this.faint) {
      if (this.rand() < 0.4) return;
      const kind = FAR[this.trees] ? this.trees : 'tree';
      this.kit.stand(once(`far-${kind}${this.snow}`, () => FAR[kind](this.snow)), x, y, z, this.rand() * 6, scale);
      return;
    }
    const kind = this.trees === 'cactus' && this.rand() < 0.4 ? 'palm' : TREES[this.trees] ? this.trees : null;
    if (!kind) { this.kit.prop(`tree${this.rand() < 0.7 ? 0 : 1}`, x, y, z, this.rand() * 6, scale, this.snow ? 0xdfe8ee : null); return; }
    this.kit.stand(once(kind + this.snow, () => TREES[kind](this.snow)), x, y, z, this.rand() * 6, scale);
  }

  car(x, z, turn = 0, y = Y) { if (!this.far && !this.faint) this.kit.stand(once('parked', parked), x, y, z, turn, 1, this.pick(PAINTS)); }

  /** A lamp on a post, its light on the ground around it. */
  lamp(x, z, h = 5.4) {
    this.kit.box(0.35, h, 0.35, 0x2c2e38, x, Y, z);
    this.kit.box(1, 0.7, 1, 0xffd896, x, Y + h, z, true);
    if (this.night) {
      this.light(x, Y + 0.35, z, 17, 15, 0xff9a48, 0.42);
      this.light(x, Y + h, z + 0.6, 6, 6, 0xffb060, 0.6, true);
    }
  }

  /** Four walls and a roof with an edge around it. `s`, `n`, `e`, `w` are the pictures of the walls. */
  block(x0, x1, z0, z1, h, { s, n = s, e, w = e, roof, tint = 0xffffff, sideTint = tint, roofTint, y = Y, rim = 1, part }) {
    const W = this.kit.walls;
    const u = y + h;
    const lit = (c, k = 1) => new THREE.Color(c).multiply(this.sun).multiplyScalar(k);
    [tint, sideTint] = [lit(tint), lit(sideTint)];
    const wall = (name, a, b, len, shade) => {
      const color = name === s && name !== e ? tint : sideTint;
      const quad = (y0, y1, cut) => W.quad(name, [a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]], shade, name === s ? tint : color, cut);
      if (!/side/.test(name)) { quad(y, u, part); return; }
      // A blind wall is as high as three floors: laid again and again up a taller one.
      const [tw, th] = [12 * UNIT, 9 * UNIT];
      for (let k = 0; k * th < h - 0.1; k++) quad(y + k * th, Math.min(u, y + (k + 1) * th), [0, 0, Math.min(1, len / tw), Math.min(1, (h - k * th) / th)]);
    };
    wall(s, [x0, z1], [x1, z1], x1 - x0, 1);
    wall(e, [x1, z1], [x1, z0], z1 - z0, this.shade);
    wall(w, [x0, z0], [x0, z1], z1 - z0, 0.92);
    wall(n, [x1, z0], [x0, z0], x1 - x0, this.shade * 0.92);
    const top = roof ?? this.pick(this.s.roofs);
    const old = 0.86 + this.rand() * 0.4;
    W.quad(top, [x0, u, z1], [x1, u, z1], [x1, u, z0], [x0, u, z0], (/^roof/.test(top) ? (this.night ? 1.2 : 1.9) : 1) * old, roofTint ?? this.s.roofTint ?? 0xffffff);
    if (rim && !this.far) this.rim(x0, x1, z0, z1, u, rim, sideTint);
    return u;
  }

  /** The low wall around a roof: what makes a box a building when it is seen from above. */
  rim(x0, x1, z0, z1, u, h = 1, tint = 0xffffff) {
    const W = this.kit.walls;
    const color = new THREE.Color(this.s.rim).multiply(new THREE.Color(tint).lerp(new THREE.Color(0xffffff), 0.6)).multiplyScalar(this.night ? 0.42 : 0.95);
    const t = 0.7;
    const v = u + h;
    const q = (a, b, c, d, shade) => W.quad('m_white', a, b, c, d, shade, color);
    // The top of the wall, then its two faces, all the way round.
    q([x0, v, z1], [x1, v, z1], [x1 - t, v, z1 - t], [x0 + t, v, z1 - t], 1.15);
    q([x1, v, z1], [x1, v, z0], [x1 - t, v, z0 + t], [x1 - t, v, z1 - t], 1.05);
    q([x1, v, z0], [x0, v, z0], [x0 + t, v, z0 + t], [x1 - t, v, z0 + t], 1.1);
    q([x0, v, z0], [x0, v, z1], [x0 + t, v, z1 - t], [x0 + t, v, z0 + t], 1.2);
    q([x0, u, z1], [x1, u, z1], [x1, v, z1], [x0, v, z1], 0.85);
    q([x1, u, z1], [x1, u, z0], [x1, v, z0], [x1, v, z1], 0.5);
    q([x0, u, z0], [x0, u, z1], [x0, v, z1], [x0, v, z0], 0.8);
    q([x1, u, z0], [x0, u, z0], [x0, v, z0], [x1, v, z0], 0.5);
    q([x0 + t, u, z0 + t], [x1 - t, u, z0 + t], [x1 - t, v, z0 + t], [x0 + t, v, z0 + t], 0.75);
    q([x0 + t, u, z1 - t], [x0 + t, u, z0 + t], [x0 + t, v, z0 + t], [x0 + t, v, z1 - t], 0.45);
    q([x1 - t, u, z0 + t], [x1 - t, u, z1 - t], [x1 - t, v, z1 - t], [x1 - t, v, z0 + t], 0.7);
  }

  /** What people leave on a roof. */
  clutter(x0, x1, z0, z1, u, h) {
    const { kit, rand } = this;
    const [w, d] = [x1 - x0, z1 - z0];
    if (this.far || w < 9 || d < 8) return;
    const brick = this.s.rim === STYLES.brick.rim;
    // Three places that never touch: at the back on either side, and in front.
    const spots = [[x0 + w * 0.24, z0 + d * 0.3], [x1 - w * 0.24, z0 + d * 0.3], [x0 + w * (0.3 + rand() * 0.4), z1 - d * 0.28]].sort(() => rand() - 0.5);
    const things = {
      tank: () => kit.stand(once('tank', tank), 0, 0, 0, rand() * 3),
      hut: () => {
        kit.box(4.6, 3.8, 4.4, brick ? 0x6e4a42 : 0x9a938c, 0, 0, 0);
        kit.box(5.2, 0.4, 5, 0x4c4650, 0, 3.8, 0);
        kit.box(1.5, 2.6, 0.2, rand() < 0.5 ? 0xffb45e : 0x3a2a26, 0.8, 0, 2.3, true);
      },
      chimneys: () => {
        const n = 1 + Math.floor(rand() * 3);
        for (let i = 0; i < n; i++) { kit.box(1.1, 3, 1.3, 0x7a4238, i * 1.5 - 1, 0, 0); kit.box(1.4, 0.35, 1.6, 0x4e4448, i * 1.5 - 1, 3, 0); }
      },
      cold: () => {
        for (const dx of [-1.7, 1.7]) { kit.box(2.6, 1.7, 2.2, 0x9a9ca4, dx, 0.3, 0); kit.post(0.85, 0.85, 0.15, 0x33343c, dx, 2, 0, false, 8); }
        kit.box(1, 0.8, 5, 0x82848c, 3.6, 0.2, 0);
      },
      glass: () => { kit.add(gable(5.4, 1.5, 3), this.night ? 0xffc36a : 0xa8c8d4, 0, 0.7, 0, this.night); kit.box(5.8, 0.7, 3.4, 0x55505a, 0, 0, 0); if (this.night) this.light(sx, u + 1.4, sz, 13, 11, 0xffa850, 0.35); },
      wash: () => {
        for (const dx of [-3, 3]) kit.box(0.2, 2.8, 0.2, 0x8a8078, dx, 0, 0);
        [0xf0e8d8, 0xc0463a, 0x4a7fa4, 0xe8b84a, 0xf0e8d8].forEach((c, i) => kit.box(0.9, 1.3 + (i % 2) * 0.5, 0.1, c, -2.2 + i * 1.1, 2.5 - 1.3 - (i % 2) * 0.5, 0));
      },
      aerial: () => { kit.box(0.18, 5, 0.18, 0xb8b2ae, 0, 0, 0); for (const [y, l] of [[4.8, 2.6], [4.1, 3.2], [3.4, 2]]) kit.box(l, 0.14, 0.14, 0xb8b2ae, 0, y, 0); },
      coop: () => { kit.box(3.6, 2.2, 2.2, 0x8a6a4a, 0, 0.5, 0); kit.box(4, 0.25, 2.8, 0x4a5a50, 0, 2.7, 0); kit.box(3, 1, 0.1, 0x2a2220, 0, 1.1, 1.12); },
    };
    const [odds, much] = brick
      ? [{ hut: 5, chimneys: 5, glass: 2, wash: 1.6, aerial: 3, cold: 1.5, coop: 1.2, ...(h > 17 ? { tank: 4 } : {}) }, 0.72]
      : this.s === STYLES.adobe ? [{ cold: 4, aerial: 3, chimneys: 1 }, 0.45] : [{ cold: 5, hut: 4, aerial: 2, glass: 1.4 }, 0.62];
    let [sx, sz] = [0, 0];
    for (const [x, z] of spots) {
      if (rand() > much) continue;
      const name = this.weighed(odds);
      if (name !== 'aerial' && name !== 'chimneys') delete odds[name];
      [sx, sz] = [x, z];
      kit.at(x, u, z, things[name]);
    }
  }

  /** A picture as large as a wall, on legs over a roof or a car park, lit from below. */
  board(x, y, z, w = 15, name = this.pick(['b_box', 'b_shoe', 'b_palm', 'b_disc'])) {
    const h = w * 0.48;
    const { kit } = this;
    for (const dx of [-0.36, 0, 0.36]) kit.box(0.45, 3 + h, 0.45, 0x2f2c36, x + dx * w, y, z - 0.6);
    kit.box(w + 1, h + 1, 0.4, 0x26232c, x, y + 2.5, z - 0.3);
    kit.walls.panel(name, w, h, x, y + 3, z);
    kit.box(w, 0.25, 0.8, 0x55505a, x, y + 2.2, z + 0.5);
    if (this.night) this.light(x, y + 3 + h / 2, z + 0.4, w * 1.9, h * 2.4, 0xffc890, 0.3, true);
  }

  paint() { return new THREE.Color(this.pick(this.s.paint)).multiplyScalar(0.82 + this.rand() * 0.18).getHex(); }

  /** The front that suits a height, the tall ones first when there is room for them. */
  front(reach, wide = 99) {
    const fit = {};
    for (const [name, n] of Object.entries(this.s.houses)) {
      const [w, h] = sizeOf(name);
      if (h > Math.max(reach, 14.5) || w > wide * 1.3) continue;
      fit[name] = n * (0.12 + (h / Math.max(reach, 14.5)) ** 2);
    }
    return Object.keys(fit).length ? this.weighed(fit) : 'f_low';
  }

  /** Under the shop windows, the pavement is lit. */
  spill(name, x, z, w) {
    if (this.night && /^f_(low|tene|loft|stone|pale|tower)|store|t_(deco|stucco|creole|glass|step|slab|pueblo)/.test(name)) {
      this.light(x, Y + 0.25, z + 3.2, w * 1.15, 14, 0xff9a48, 0.5);
    }
  }

  /** A sign sticking out over the pavement: light in one colour, too far away to read. */
  neon(name, x0, x1, z, h) {
    const { kit, rand } = this;
    if (this.far || !this.signs || !/^f_(low|tene|loft|stone|pale|tower)|store|t_(deco|stucco|creole|glass|step|pueblo)/.test(name) || rand() > (this.kit.south ? 0.6 : 0.36)) return;
    const c = this.pick([0xff2f6e, 0x30d8ff, 0xff5a28, 0xffb52e, 0x4fe08a, 0xff3fa4]);
    const tall = Math.min(h - 7, 4 + rand() * 5);
    const x = rand() < 0.5 ? x0 + 1.6 : x1 - 1.6;
    if (tall < 3) return;
    kit.box(1, tall + 0.8, 2.6, 0x1c1a26, x, Y + 6, z + 1.4);
    kit.box(1.2, tall, 1.9, this.night ? c : new THREE.Color(c).lerp(new THREE.Color(0x8a7a70), 0.35).getHex(), x, Y + 6.4, z + 1.5, true);
    if (!this.night) return;
    this.light(x, Y + 6.4 + tall / 2, z + 2.9, 11, tall * 2.4, c, 0.6, true);
    this.light(x, Y + 0.5, z + 4, 12, 12, c, 0.4);
    // The street is still wet from the afternoon.
    if (this.kit.south) this.light(x, 0.4, z + 13, 4.5, 26, c, 0.42);
  }

  /** One house between two walls. Returns the height of its roof. */
  house(name, x0, x1, z0, z1, { back, y = Y, h } = {}) {
    const [fw, fh] = sizeOf(name);
    const tint = this.paint();
    const side = this.pick(this.s.side);
    const high = h ?? Math.min(fh * 1.12, ((x1 - x0) * fh) / fw);
    const plain = side === 't_side' ? tint : 0xffffff;
    // A tower has windows all round.
    const all = fh > 60 ? name : side;
    const u = this.block(x0, x1, z0, z1, high, { s: name, n: back ?? all, e: all, tint, sideTint: all === name ? tint : this.s.sideTint ?? plain, y });
    this.clutter(x0, x1, z0, z1, u, high);
    this.spill(name, (x0 + x1) / 2, z1, x1 - x0);
    this.neon(name, x0, x1, z1, high);
    this.mark?.(high, (x0 + x1) / 2, u, (z0 + z1) / 2);
    return u;
  }

  /** Houses wall to wall from `x0` to `x1`, their doors on `z1`. */
  row(x0, x1, z0, z1, reach) {
    const { rand } = this;
    let x = x0;
    let last = '';
    while (x1 - x > 9.5) {
      const room = x1 - x;
      let name = this.front(reach * (0.7 + rand() * 0.45), room);
      if (name === last) name = this.front(reach, room);
      last = name;
      let w = sizeOf(name)[0] * (0.9 + rand() * 0.16);
      if (room - w < 9.5) w = Math.min(room, sizeOf(name)[0] * 1.25);
      // No two houses are as deep as each other, and some stand back from the street.
      this.house(name, x, x + w, z0 + (rand() < 0.5 ? rand() * 2.5 : 0), z1 - (rand() < 0.3 ? 1.2 : 0));
      x += w;
    }
  }

  /** Something for the wall that looks at nothing. */
  bins(x, z) { if (!this.far) this.kit.stand(once('skip', skip), x, Y, z, this.rand() < 0.5 ? 0 : Math.PI / 2); }

  rows(c, reach) {
    const { rand } = this;
    const [a, b] = [12.5 + rand() * 3.5, 12.5 + rand() * 3.5];
    this.kit.walls.floor('g_yard', R * 2, R * 2 - a - b, c.x, Y + 0.08, c.z + (a - b) / 2);
    for (const [z0, z1, k] of [[c.z - R, c.z - R + a, 1.15], [c.z + R - b, c.z + R, 0.9]]) {
      // Now and then an alley cuts the row in two.
      if (rand() < 0.3) {
        const cut = c.x + (rand() < 0.5 ? -1 : 1) * 5;
        this.row(c.x - R, cut - 2.6, z0, z1, reach * k);
        this.row(cut + 2.6, c.x + R, z0, z1, reach * k * (0.7 + rand() * 0.5));
        this.bins(cut, (z0 + z1) / 2);
      } else this.row(c.x - R, c.x + R, z0, z1, reach * k * (0.8 + rand() * 0.4));
    }
    if (rand() < 0.6) this.tree(c.x + (rand() - 0.5) * 26, c.z + (a - b) / 2, 0.8);
  }

  /** Houses on all four sides, and in the middle a yard with a tree and somebody's washing. */
  ring(c, reach) {
    const { rand, kit } = this;
    const d = 11.5;
    this.row(c.x - R, c.x + R, c.z - R, c.z - R + d, reach * 1.1);
    const lit = this.s.houses.f_tene ? ['f_tene', 'f_tan', 'brown1'] : Object.keys(this.s.houses).slice(0, 3);
    for (const s of [-1, 1]) {
      const x = c.x + s * (R - 5.5);
      const name = lit.find((n) => sizeOf(n)[1] <= Math.max(reach, 15)) ?? 'f_low';
      const h = Math.min(sizeOf(name)[1], Math.max(12, reach * (0.7 + rand() * 0.3)));
      const tint = this.paint();
      const u = this.block(x - 5.5, x + 5.5, c.z - R + d, c.z + R - d, h, { s: this.s.side[0], e: name, tint, sideTint: tint });
      this.clutter(x - 5.5, x + 5.5, c.z - R + d, c.z + R - d, u, h);
    }
    this.row(c.x - R, c.x + R, c.z + R - d, c.z + R, reach * 0.8);
    kit.walls.floor(rand() < 0.5 ? 'g_yard' : 'g_dirt', 16.5, 16, c.x, Y + 0.08, c.z);
    this.tree(c.x - 3, c.z - 2, 1);
    if (this.night) this.light(c.x + 3, Y + 0.4, c.z, 16, 14, 0xffa050, 0.5);
  }

  tower(c, reach) {
    const { rand, kit } = this;
    kit.walls.floor('g_yard', R * 2, R * 2, c.x, Y + 0.08, c.z, this.snow ? 0xd8e0ee : 0xe8ddd0);
    const fits = this.s.towers.filter((n) => sizeOf(n)[1] < reach * 1.15);
    const name = fits.length ? this.pick(fits) : this.front(reach);
    const [fw, fh] = sizeOf(name);
    const [w, d] = [fw * (0.95 + rand() * 0.12), 20 + rand() * 4];
    const h = Math.min(fh * 1.3, Math.max(fh * 0.8, reach));
    const [x, z] = [c.x + (rand() - 0.5) * 5, c.z - 4];
    const tint = this.paint();
    const u = this.block(x - w / 2, x + w / 2, z - d / 2, z + d / 2, h, { s: name, e: name, tint, roof: 'r_gravel', rim: 1.4 });
    // The city of the skyscrapers steps back as it climbs; the glass ones only hide their machines.
    let top = u;
    if (name !== 't_glass' && name !== 't_slab') {
      for (const [k, m] of [[0.68, 0.24], [0.4, 0.13]]) top = this.block(x - (w * k) / 2, x + (w * k) / 2, z - (d * k) / 2, z + (d * k) / 2, h * m, { s: name, e: name, tint, y: top, part: [0.16, 0.99 - m * 1.2, 0.84, 0.99], roof: 'r_gravel' });
      kit.post(0.7, 0.15, 14, 0xb8b2ae, x, top, z, false, 5);
      kit.ball(0.9, 0xff3b30, x, top + 14, z, true);
    } else {
      this.block(x - w * 0.3, x + w * 0.3, z - d * 0.3, z + d * 0.25, 5, { s: 't_side', e: 't_side', y: u, tint: 0x9a9aa8, roof: 'r_gravel', rim: 0.5 });
      if (rand() < 0.5) { kit.box(0.5, 13, 0.5, 0xb8b2ae, x + w * 0.2, u + 5, z); kit.ball(0.9, 0xff3b30, x + w * 0.2, u + 18, z, true); }
    }
    this.mark?.(top - Y, x, top, z);
    this.spill(name, x, z + d / 2, w * 1.3);
    if (this.night) this.light(x, Y + 0.3, z, w * 2.3, d * 2.3, 0xff9a58, 0.4);
    for (const dx of [-15, -7, 7, 15]) this.tree(c.x + dx, c.z + R - 3, 0.75);
    this.car(c.x - 12, c.z + 11, Math.PI / 2);
  }

  park(c) {
    const { rand, kit } = this;
    kit.walls.floor('g_park', R * 2, R * 2, c.x, Y + 0.08, c.z, this.snow ? 0xe6f0ff : this.s.lawn ?? 0xffffff);
    for (const [a, b] of [[-14, -5], [-14, 5], [14, -5], [14, 5], [-5, -14], [5, -14], [-5, 15], [5, 15], [-9, -15.5], [15.5, -11]]) {
      if (rand() < 0.92) this.tree(c.x + a + rand() * 2 - 1, c.z + b + rand() * 2 - 1, 0.85 + rand() * 0.5);
    }
    kit.post(2.6, 2.4, 1.2, 0xb8b0a4, c.x, Y, c.z, false, 10);
    kit.post(0.7, 0.5, 4, 0xa09a92, c.x, Y + 1.2, c.z, false, 6);
    for (const [a, b] of [[-8, -8], [8, 8], [8, -8], [-8, 8]]) this.lamp(c.x + a, c.z + b);
    for (const [a, b] of [[-6, 11], [10.5, 5], [-11, -5]]) kit.box(3, 0.7, 1, 0x7a5236, c.x + a, Y, c.z + b);
  }

  /** A ball court under its lamps, a sprayed wall at one end. */
  court(c, reach) {
    const { kit } = this;
    this.row(c.x - R, c.x + R, c.z - R, c.z - R + 12, Math.max(reach, 15));
    const [z, w, d] = [c.z + 7, 36, 21];
    kit.walls.floor('g_court', w, d, c.x, Y + 0.08, z);
    for (const s of [-1, 1]) {
      const x = c.x + s * 14.6;
      kit.box(0.4, 6, 0.4, 0x4a4c58, x + s * 1.2, Y, z);
      kit.box(0.25, 2.2, 3.4, 0xf0ece0, x + s * 0.6, Y + 4.4, z);
      kit.box(1.3, 0.2, 1.3, 0xff6a2a, x - s * 0.2, Y + 4.7, z, true);
      // The fence: posts and two rails say wire well enough from up here.
      for (let k = 0; k < 4; k++) kit.box(0.25, 5, 0.25, 0x6a6e7a, c.x + s * 18.4, Y, z - 10 + k * 6.8);
      for (const y of [2.4, 4.9]) kit.box(0.16, 0.16, 21, 0x6a6e7a, c.x + s * 18.4, Y + y, z);
      for (const b of [-9.5, 9.5]) {
        kit.box(0.4, 8.5, 0.4, 0x3a3c48, c.x + s * 17.4, Y, z + b);
        kit.box(1.8, 0.8, 0.9, 0xfff2d0, c.x + s * 17, Y + 8.5, z + b, true);
      }
    }
    kit.box(15, 5.4, 0.8, 0x6a5a58, c.x, Y, z - 10.6);
    kit.walls.panel('b_wall', 14.4, 5.2, c.x, Y + 0.1, z - 10.1);
    if (this.night) { this.light(c.x, Y + 0.3, z, 54, 38, 0xffd8a0, 0.62); for (const s of [-1, 1]) for (const b of [-9.5, 9.5]) this.light(c.x + s * 17, Y + 8.9, z + b + 0.6, 9, 9, 0xffe0b0, 0.6, true); }
    // Five against five, or near enough.
    for (let i = 0; i < 7; i++) {
      const [a, b] = [c.x + (this.rand() - 0.5) * 27, z + (this.rand() - 0.5) * 15];
      kit.box(0.9, 1.4, 0.6, [0x8a5a3c, 0x5f3d2a, 0x74492f][i % 3], a, Y, b); kit.box(1.2, 1.3, 0.8, i % 2 ? 0xe8e0cc : 0xd83a34, a, Y + 1.3, b); kit.box(0.8, 0.8, 0.8, [0x8a5a3c, 0x5f3d2a, 0xc98f68][i % 3], a, Y + 2.6, b);
    }
  }

  lot(c, reach) {
    const { kit, rand } = this;
    this.row(c.x - R, c.x + R, c.z - R, c.z - R + 13, reach);
    const z = c.z + 6.5;
    kit.walls.floor('g_lot', R * 2, 25, c.x, Y + 0.08, z);
    // The stalls of the picture: twelve posts, 16.4 of its 200 units apart.
    for (let i = 0; i < 11; i++) for (const s of [-1, 1]) if (rand() < 0.3) this.car(c.x - R + 3.45 + i * 3.12, z + s * 7.7, rand() < 0.5 ? 0 : Math.PI);
    kit.box(3.4, 3.2, 3, 0xc9a24a, c.x + 16, Y, z);
    kit.box(4, 0.4, 3.6, 0x8a2f2a, c.x + 16, Y + 3.2, z);
    kit.box(2.4, 1.2, 0.2, 0xffd896, c.x + 16, Y + 1.5, z + 1.55, true);
    this.lamp(c.x - 8, z, 7);
    this.lamp(c.x + 7, z, 7);
    this.board(c.x - 9, Y, c.z - 4.5, 16);
  }

  /** Three slabs of flats in worn grass. */
  flats(c, reach) {
    const { kit } = this;
    kit.walls.floor('g_park', R * 2, R * 2, c.x, Y + 0.08, c.z, 0xd8c8b0);
    const h = Math.max(24, Math.min(58, reach * 1.1));
    const cut = [0, 0, 1, Math.min(1, h / sizeOf('t_proj')[1])];
    for (const [x, z, w, d, k] of [[-6, -13.5, 25, 10, 1], [7, 3, 23, 10, 0.92]]) {
      const tint = this.paint();
      const u = this.block(c.x + x - w / 2, c.x + x + w / 2, c.z + z - d / 2, c.z + z + d / 2, h * k, { s: 't_proj', e: 't_sidebrick', tint, sideTint: tint, part: [0, 0, 1, cut[3] * k], roof: 'r_gravel' });
      kit.box(6, 4, 5, 0x6e4a42, c.x + x, u, c.z + z);
      this.mark?.(h * k, c.x + x, u + 4, c.z + z);
      if (this.night) this.light(c.x + x, Y + 0.4, c.z + z + d / 2 + 3, 16, 12, 0xffc070, 0.5);
    }
    for (const [a, b] of [[-15, 1], [-14, 11], [-5, 15], [15, -13], [16, -5], [4, 15.5]]) this.tree(c.x + a, c.z + b);
    this.lamp(c.x - 9, c.z + 8);
  }

  church(c) {
    const { kit, night, s } = this;
    kit.walls.floor('g_park', R * 2, R * 2, c.x, Y + 0.08, c.z, this.snow ? 0xe6f0ff : this.s.lawn ?? 0xe8dcc0);
    const south = !!this.s.lawn || s === STYLES.stucco;
    const stone = s === STYLES.adobe || s === STYLES.stucco || s === STYLES.creole ? 0xffe8cc : 0xd8c8c0;
    const at = c.x - 4;
    const wall = { s: 't_side', e: 't_side', tint: stone, rim: 0, roof: 'r_gravel' };
    this.block(at - 7, at + 7, c.z - 16, c.z + 8, 12, wall);
    kit.add(gable(24.6, 7, 15.4).rotateY(Math.PI / 2), this.snow ? 0xe8eef6 : south ? 0xa8502f : 0x5a4450, at, Y + 12, c.z - 4);
    const u = this.block(at - 4, at + 4, c.z + 6, c.z + 13, 24, { ...wall, rim: 1 });
    kit.add(new THREE.CylinderGeometry(0.1, 5.2, 14, 4).rotateY(Math.PI / 4), this.snow ? 0xe8eef6 : south ? 0xa8502f : 0x4a5a58, at, u + 7, c.z + 9.5);
    kit.box(0.3, 3.4, 0.3, 0xe8b330, at, u + 13.6, c.z + 9.5); kit.box(1.8, 0.3, 0.3, 0xe8b330, at, u + 15.6, c.z + 9.5);
    kit.add(new THREE.CylinderGeometry(1.8, 1.8, 0.4, 12).rotateX(Math.PI / 2), night ? 0xff8a4a : 0x8a4a5a, at, Y + 11, c.z + 13.1, night);
    kit.box(2.6, 4.6, 0.4, 0x5a2a1c, at, Y, c.z + 13); kit.box(1.8, 3, 0.3, night ? 0xffc870 : 0x3a2a24, at, Y + 17, c.z + 13.1, night);
    for (let i = 0; i < 4; i++) for (const k of [-1, 1]) kit.box(0.4, 5.4, 1.7, night ? [0xffa040, 0xd85a4a, 0x5aa0d0, 0xffc860][i] : 0x6a5a7a, at + k * 7.1, Y + 3.4, c.z - 13 + i * 5.4, night);
    if (night) { this.light(at, Y + 0.4, c.z + 16, 18, 12, 0xffa850, 0.6); this.light(at + 11, Y + 0.4, c.z - 4, 12, 26, 0xff9a50, 0.35); }
    for (let i = 0; i < 8; i++) kit.box(1, 1.6, 0.4, 0xa8a4a4, c.x + 9 + (i % 4) * 2.6, Y, c.z - 9 + Math.floor(i / 4) * 5);
    for (const [a, b] of [[8, -15], [16, -15], [15, 2], [8, 9], [15, 13], [-15, -14], [-15, 5], [-14, 14]]) this.tree(c.x + a, c.z + b);
  }

  /** The open ground around a place, so that it does not stand on an empty plate. */
  yard(c) {
    const { kit } = this;
    kit.walls.floor('g_yard', R * 2, 17, c.x, Y + 0.08, c.z + 11, 0x9c8ea0);
    for (const s of [-1, 1]) {
      for (let k = 0; k < 3; k++) kit.box(0.25, 3, 0.25, 0x4a4c58, c.x + s * 18.6, Y, c.z - 14 + k * 13);
      for (const y of [1.4, 2.9]) kit.box(0.16, 0.16, 27, 0x4a4c58, c.x + s * 18.6, Y + y, c.z - 1);
    }
    this.tree(c.x - 14, c.z - 17, 0.8);
    this.tree(c.x + 12, c.z - 17, 0.7);
  }

  /** Nobody has built here for years. */
  dirt(c, reach) {
    const { kit, night } = this;
    kit.walls.floor('g_dirt', R * 2, R * 2, c.x, Y + 0.08, c.z, this.snow ? 0xdfe6f4 : 0xffffff);
    const w = 17;
    const name = this.front(Math.max(reach, 18), w);
    const u = this.house(name, c.x - R, c.x - R + w, c.z - R, c.z - R + 15);
    this.row(c.x + 3, c.x + R, c.z - R, c.z - R + 13, reach * 0.8);
    // The wall where the next house used to lean.
    kit.walls.quad('b_wall', [c.x - R + w + 0.15, Y, c.z - R + 14], [c.x - R + w + 0.15, Y, c.z - R + 1], [c.x - R + w + 0.15, Y + Math.min(7, u - 2), c.z - R + 1], [c.x - R + w + 0.15, Y + Math.min(7, u - 2), c.z - R + 14], 0.8);
    kit.box(18, 4.6, 0.7, 0x7a5a50, c.x + 7, Y, c.z - 2);
    kit.walls.panel('b_wall', 15, 4.4, c.x + 7, Y + 0.1, c.z - 1.6);
    for (let k = 0; k < 6; k++) kit.box(0.25, 3.4, 0.25, 0x6a6e7a, c.x - 18 + k * 7.2, Y, c.z + 18);
    for (const y of [1.6, 3.3]) kit.box(36, 0.16, 0.16, 0x6a6e7a, c.x, Y + y, c.z + 18);
    kit.post(0.9, 0.9, 1.8, 0x5a3428, c.x - 5, Y, c.z + 7, false, 8);
    kit.add(new THREE.ConeGeometry(0.8, 2, 5), 0xffa030, c.x - 5, Y + 2.6, c.z + 7, true);
    if (night) this.light(c.x - 5, Y + 0.4, c.z + 7, 24, 20, 0xff7a28, 0.75);
    this.bins(c.x + 13, c.z + 4);
    this.car(c.x + 4, c.z + 9, 0.5);
    this.tree(c.x - 14, c.z + 8);
    this.tree(c.x + 15, c.z + 14, 0.7);
  }

  /** Small houses with a pitched roof, a lawn and a car. */
  homes(c) {
    const { kit, rand } = this;
    const dry = this.s === STYLES.adobe;
    kit.walls.floor(dry ? 'g_dirt' : 'g_park', R * 2, R * 2, c.x, Y + 0.05, c.z, this.snow ? 0xe6f0ff : 0xffffff);
    kit.walls.floor(dry ? 'g_dirt' : 'g_dirt', R * 2, 5, c.x, Y + 0.08, c.z, 0xc8b89a);
    for (const row of [-1, 1]) for (let i = 0; i < 2; i++) {
      if (rand() < 0.12) { this.tree(c.x - 9 + i * 19, c.z + row * 11, 1.2); continue; }
      const w = 14 + rand() * 2.5;
      const [x, z] = [c.x - 10 + i * 19.5 + rand() * 1.5, c.z + row * 11 - 2 + rand()];
      const color = new THREE.Color(this.pick([0xffffff, 0xf0d8b8, 0xc8dce8, 0xf0c8b8, 0xd8e4c4])).getHex();
      const name = dry ? 't_adobe' : 't_home';
      const u = this.block(x - w / 2, x + w / 2, z - 4.5, z + 4.5, 6, { s: name, e: 't_side', tint: dry ? 0xffffff : color, sideTint: dry ? this.s.sideTint : color, rim: dry ? 0.7 : 0, roof: 'r_gravel' });
      if (!dry) {
        kit.add(gable(w + 1.4, 4, 10.6), this.snow ? 0xe8eef6 : this.pick([0x6a4038, 0x4a4a58, 0x5a5044, 0x7a4a34]), x, u, z);
        kit.box(1.2, 3, 1.2, 0x7a4238, x + w * 0.25, u + 1.5, z - 2);
      }
      if (this.night) this.light(x, Y + 0.4, z + 7.5, 15, 9, 0xffa850, 0.45);
      if (rand() < 0.5) this.car(x + w / 2 + 2.4, z + 4, 0);
      this.tree(x - w / 2 - 1.5 + rand(), z + 6.5, 0.8);
    }
  }

  /** A works: long halls with saw-tooth roofs, a chimney, a gas holder. */
  works(c) {
    const { kit, night } = this;
    kit.walls.floor('g_yard', R * 2, R * 2, c.x, Y + 0.08, c.z, 0xc8b8a8);
    const name = 'warehouse';
    const tint = this.paint();
    const u = this.block(c.x - R, c.x + 7, c.z - 12, c.z + 7, 11.5, { s: name, e: 'side', tint, roof: 'roof1' });
    for (let i = 0; i < 4; i++) {
      const x = c.x - R + 3.6 + i * 6.3;
      kit.add(gable(17, 3.4, 5.6).rotateY(Math.PI / 2), this.snow ? 0xe8eef6 : 0x57505c, x, u, c.z - 2.5);
      kit.box(0.3, 1.1, 13, night ? 0xd88a3c : 0x9ab8c4, x + 1.9, u + 0.9, c.z - 2.5, night);
    }
    kit.post(2.1, 1.4, 30, 0x8a4a3c, c.x + 12, Y, c.z - 13, false, 10);
    for (const y of [22, 26]) kit.post(1.75, 1.7, 1.4, 0xe8dcc8, c.x + 12, Y + y, c.z - 13, false, 10);
    kit.post(6.4, 6.4, 12, 0x6a8078, c.x + 12, Y, c.z + 2, false, 16);
    kit.post(6.4, 1, 2, 0x7a9088, c.x + 12, Y + 12, c.z + 2, false, 16);
    for (let i = 0; i < 8; i++) { const t = (i / 8) * Math.PI * 2; kit.box(0.4, 17, 0.4, 0x3a4644, c.x + 12 + Math.cos(t) * 7, Y, c.z + 2 + Math.sin(t) * 7); }
    for (let i = 0; i < 3; i++) kit.walls.box(11, 5, 5.2, c.x - 12 + i * 12, Y, c.z + 14, { front: 'm_box', top: 'm_box', tint: [0xb0503a, 0x4a8096, 0xc9973a][i] });
    this.lamp(c.x + 2, c.z + 10, 7);
    this.car(c.x - 2, c.z + 10.5, 1.4);
  }

  /** Rooms around a pool. */
  pool(c) {
    const { kit, night } = this;
    kit.walls.floor('g_yard', R * 2, R * 2, c.x, Y + 0.08, c.z, 0xf0dcc0);
    const tint = this.paint();
    const roof = this.pick(['r_tile', 'r_gravel']);
    const long = { s: this.s === STYLES.adobe ? 't_pueblo' : 't_stucco', e: 't_side', tint, sideTint: this.s.sideTint ?? tint, roof };
    this.block(c.x - R, c.x + R - 22, c.z - R, c.z - R + 11, 13, long);
    this.block(c.x + R - 22, c.x + R, c.z - R, c.z - R + 11, 13, long);
    const wing = this.block(c.x - R, c.x - R + 10, c.z - R + 11, c.z + 13, 9, { s: 't_side', e: 't_stucco', tint, sideTint: tint, roof });
    if (roof === 'r_gravel') this.clutter(c.x - R, c.x - R + 10, c.z - R + 11, c.z + 13, wing, 9);
    kit.walls.floor('g_pool', 21, 14, c.x + 5, Y + 0.14, c.z + 2.5);
    if (night) this.light(c.x + 5, Y + 0.4, c.z + 2.5, 26, 18, 0x30c8e8, 0.7);
    for (const [a, b] of [[-6, -5], [17, -5], [17, 9], [-6, 10], [6, 16], [14, 16]]) this.tree(c.x + a, c.z + b);
    // The sign that says there are rooms, in light and no words.
    kit.box(0.8, 15, 0.8, 0x3a3444, c.x + 16, Y, c.z + 15);
    kit.box(6, 3, 0.8, 0xff3f8a, c.x + 14, Y + 10, c.z + 15, true);
    kit.box(3.4, 3.4, 0.9, 0x37e0ff, c.x + 14, Y + 13.4, c.z + 15, true, 0);
    if (night) this.light(c.x + 14, Y + 12, c.z + 16, 22, 20, 0xff3f8a, 0.55, true);
  }

  /** Fills one block. `reach` is how high it may go. */
  fill(kind, c, reach) {
    const name = kind ?? (reach > 62 && this.rand() < 0.62 ? 'tower' : this.weighed(this.s.kinds));
    // Nothing may stand in front of a place: the flats, the church and the works are too tall for that.
    this[reach < 23 && /flats|church|works|tower/.test(name) ? 'rows' : name](c, reach);
  }
}

/**
 * The line over the streets, along x at `z`, from `x0` to `x1`: `rail` for the trains, or the road for
 * the cars. Returns its train, or null.
 */
export function elevated(town, { x0, x1, z, rail = true, stop = null, span = 18, far = 0 }) {
  const { kit, night, snow } = town;
  const W = kit.walls;
  const [H, w] = [12.6, rail ? 9.4 : 11.4];
  const iron = rail ? (snow ? 0x54646c : 0x3f6058) : 0x8f8a88;
  for (let x = x0; x < x1; x += span) {
    W.floor(rail ? 'g_rail' : 'm_dot', span, w, x + span / 2, H + 1.7, z, rail ? 0xffffff : 0x55535c);
    for (const s of [-1, 1]) {
      if (rail) {
        kit.box(span, 1.5, 0.6, iron, x + span / 2, H, z + s * (w / 2));
        kit.box(span, 0.16, 0.16, iron, x + span / 2, H + 2.9, z + s * (w / 2));
        for (const k of [0.25, 0.75]) kit.box(0.2, 1.4, 0.2, iron, x + span * k, H + 1.5, z + s * (w / 2));
        kit.box(1, H, 1, iron, x, 0, z + s * 6.2);
        // The knees between a leg and the deck.
        kit.beam([x, H - 3.4, z + s * 6.2], [x, H, z + s * 3], 0.35, iron);
      } else {
        kit.box(span, 2.4, 0.7, iron, x + span / 2, H, z + s * (w / 2));
      }
    }
    if (rail) kit.box(1, 1.2, 13.4, iron, x, H - 0.8, z);
    else { kit.box(2.4, H, 3, 0x7f7a78, x, 0, z); kit.box(2.6, 1.6, w, 0x7f7a78, x, H - 1.2, z); }
    if (night && !rail && Math.round((x - x0) / span) % 2 === 0) { kit.box(0.3, 6, 0.3, 0x3a3c48, x, H + 2, z - w / 2); W.light(x, H + 8, z - w / 2 + 0.4, 9, 9, 0xffb060, 0.7, true); W.light(x, H + 1.9, z, 22, 14, 0xff9a48, 0.4); }
  }
  // Past the last house it goes on, with less to look at.
  for (let x = x0 - far; x < x1 + far; x += span * 2) {
    if (x + span * 2 > x0 && x < x1) continue;
    W.floor(rail ? 'g_rail' : 'm_dot', span * 2, w, x + span, H + 1.7, z, rail ? 0xffffff : 0x55535c);
    kit.box(span * 2, 1.6, w, iron, x + span, H, z);
    for (const s of [-1, 1]) kit.box(1.2, H, 1.2, iron, x, 0, z + s * 4.6);
  }
  if (rail && stop !== null) {
    for (const s of [-1, 1]) {
      const at = z + s * (w / 2 + 2);
      kit.box(44, 0.7, 4, 0x8a7a68, stop, H + 1.6, at);
      kit.box(44, 0.4, 4.6, 0x6a3a34, stop, H + 7.6, at);
      for (let i = 0; i < 6; i++) kit.box(0.4, 5.4, 0.4, iron, stop - 20 + i * 8, H + 2.2, at + s * 1.5);
      for (let i = 0; i < 5; i++) kit.box(3, 0.4, 0.5, 0xffdc9a, stop - 16 + i * 8, H + 7, at, true);
      if (night) W.light(stop, H + 2.6, at, 54, 13, 0xffb860, 0.65);
    }
    for (let i = 0; i < 6; i++) kit.box(4, 0.5, 1.8, iron, stop + 24 + i * 1.7, H - i * 2.1, z + w / 2 + 2);
  }
  if (!rail) return null;
  const cars = new Walls(night, 'town');
  const [L, h] = [27, 6.2];
  for (let i = 0; i < 4; i++) {
    const x = (i - 1.5) * (L + 0.8);
    cars.box(L, h, 5.4, x, 0, 0, { front: 'm_train', side: 'm_dot', back: 'm_train', top: 'm_dot', tint: 0xffffff, tar: 0x77727a, roof: 1 });
    cars.box(L * 0.8, 0.7, 2.2, x, h, 0, { front: 'm_dot', side: 'm_dot', top: 'm_dot', tint: 0x55505a, tar: 0x66616c });
  }
  return { walls: cars, y: H + 2, z };
}
