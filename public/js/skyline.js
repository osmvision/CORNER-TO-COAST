// What makes one city different from the next: its water, its hills, its trees, one landmark, and
// the low buildings of the places a player can walk into. All of it ends up in two meshes.
import * as THREE from 'three';
import { Walls, propGeometry } from '/js/brick.js';
import { PAINTS } from '/js/places.js';
import { gable } from '/js/town.js';

const T = (water, trees, mark, more = {}) => ({ water, trees, mark, ...more });
const THEMES = {
  nyc: T('sea', 'tree', 'spire', { tall: 1.5 }),
  newark: T('sea', null, 'cranes'),
  buffalo: T('sea', 'pine', 'silos', { snow: true }),
  philly: T('river', 'tree', 'hall'),
  pittsburgh: T('river', 'tree', 'bridge', { ink: 0xe8b330, hills: 0x26301f }),
  baltimore: T('sea', 'tree', 'ship'),
  dc: T('river', 'tree', 'obelisk', { tall: 0.5 }),
  boston: T('sea', 'tree', 'lighthouse'),
  providence: T('sea', 'tree', 'dome', { tall: 0.7 }),
  detroit: T('river', null, 'stacks'),
  cleveland: T('sea', null, 'stacks'),
  cincinnati: T('river', 'tree', 'bridge', { ink: 0x4f7fc4, hills: 0x26301f }),
  chicago: T('sea', 'tree', 'wheel', { tall: 1.5 }),
  milwaukee: T('sea', 'pine', 'silos', { snow: true }),
  indianapolis: T(null, 'tree', 'track', { tall: 0.7 }),
  miami: T('sea', 'palm', 'hotels', { land: 0x4a4132 }),
  tampa: T('sea', 'palm', 'bridge', { ink: 0xe8b330, land: 0x4a4132, tall: 0.7 }),
  neworleans: T('river', 'tree', 'boat', { tall: 0.6 }),
  memphis: T('river', 'tree', 'bridge', { ink: 0x9aa4ad, tall: 0.7 }),
  birmingham: T(null, 'tree', 'stacks', { hills: 0x3a241c }),
  atlanta: T(null, 'tree', 'spire'),
  charlotte: T(null, 'tree', 'track'),
  nashville: T('river', 'tree', 'guitar', { tall: 0.7 }),
  louisville: T('river', 'tree', 'boat', { tall: 0.7 }),
  charleston_wv: T('river', 'pine', 'dome', { hills: 0x1f2d1c, tall: 0.4 }),
  houston: T(null, 'tree', 'derricks', { tall: 1.3 }),
  dallas: T(null, null, 'ball', { land: 0x3b3226, tall: 1.2 }),
  sanantonio: T('river', 'palm', 'mission', { land: 0x4a3a28, tall: 0.6 }),
  elpaso: T('river', 'cactus', 'star', { land: 0x54402b, hills: 0x5a3d2b, tall: 0.5 }),
  okc: T(null, null, 'derricks', { land: 0x54331f, tall: 0.7 }),
  vegas: T(null, 'palm', 'casino', { land: 0x5a452e, hills: 0x5a4334, tall: 0.6 }),
  phoenix: T(null, 'cactus', 'mesa', { land: 0x5f4029, hills: 0x6b3f2a, tall: 0.6 }),
  albuquerque: T('river', 'cactus', 'balloons', { land: 0x5f4a33, hills: 0x5c3f38, tall: 0.4 }),
  la: T(null, 'palm', 'letters', { land: 0x453a2a, hills: 0x3f3a26, tall: 0.9 }),
  sandiego: T('sea', 'palm', 'ship', { land: 0x4a4132, tall: 0.7 }),
  sf: T('sea', 'pine', 'bridge', { ink: 0xc2452d, hills: 0x2f3524 }),
  oakland: T('sea', 'tree', 'cranes', { tall: 0.6 }),
  seattle: T('sea', 'pine', 'needle', { hills: 0x22302a }),
  portland: T('river', 'pine', 'bridge', { ink: 0x4d8a6a, hills: 0x1d2d22, tall: 0.7 }),
  denver: T(null, 'pine', 'dome', { hills: 0x3a4454, snow: true }),
  saltlake: T(null, 'pine', 'temple', { hills: 0x4a4a55, snow: true, tall: 0.5 }),
  stlouis: T('river', 'tree', 'arch', { tall: 0.7 }),
  kansascity: T('river', 'tree', 'fountain', { tall: 0.7 }),
  minneapolis: T('river', 'pine', 'silos', { snow: true }),
};
/** The stone a city is built of: see STYLES in town.js. */
const STYLE = {
  snow: ['buffalo', 'milwaukee', 'minneapolis', 'denver', 'saltlake'],
  stucco: ['miami', 'tampa', 'la', 'sandiego', 'sf', 'vegas'],
  adobe: ['phoenix', 'albuquerque', 'elpaso', 'sanantonio'],
  creole: ['neworleans'],
  steel: ['chicago', 'houston', 'dallas', 'atlanta', 'charlotte', 'seattle', 'portland', 'nashville', 'oakland', 'kansascity', 'indianapolis', 'okc'],
};
/** Trains over the streets in the old cities, a road on stilts in those built for cars. */
const RAIL = ['nyc', 'chicago', 'philly', 'boston'];
const ROAD = ['la', 'houston', 'dallas', 'atlanta', 'detroit', 'miami', 'sandiego', 'phoenix', 'kansascity', 'charlotte', 'okc', 'oakland', 'seattle'];
export function themeOf(id) {
  const t = THEMES[id] ?? T(null, 'tree', 'spire');
  return {
    ...t,
    style: Object.keys(STYLE).find((s) => STYLE[s].includes(id)) ?? 'brick',
    line: RAIL.includes(id) ? 'rail' : ROAD.includes(id) ? 'road' : null,
  };
}

/** Collects simple shapes, then draws them all in two calls: lit by the street, or glowing. The walls are a third. */
export class Kit {
  constructor(night = false) {
    this.heaps = [[], []];
    this.walls = new Walls(night);
    this.off = [0, 0, 0];
  }

  /** Everything `make` draws stands around this point. */
  at(x, y, z, make) {
    this.off = [x, y, z];
    make();
    this.off = [0, 0, 0];
  }

  /** A shape with colours of its own. */
  stand(source, x, y, z, turn = 0, scale = 1) {
    const geo = source.clone();
    if (scale !== 1) geo.scale(scale, scale, scale);
    if (turn) geo.rotateY(turn);
    geo.translate(x, y, z);
    this.heaps[0].push(geo);
  }

  /** A car, a lamp or a tree from the open kits, standing on `y`. */
  prop(name, x, y, z, turn = 0, scale = 1, tint = null) {
    const geo = propGeometry(name).clone();
    if (scale !== 1) geo.scale(scale, scale, scale);
    if (turn) geo.rotateY(turn);
    geo.translate(x + this.off[0], y + this.off[1], z + this.off[2]);
    if (tint !== null) {
      const c = new THREE.Color(tint);
      const at = geo.attributes.color;
      for (let i = 0; i < at.count; i++) at.setXYZ(i, at.getX(i) * c.r, at.getY(i) * c.g, at.getZ(i) * c.b);
    }
    this.heaps[0].push(geo);
  }

  add(geo, color, x, y, z, lit = false) {
    geo.translate(x + this.off[0], y + this.off[1], z + this.off[2]);
    const c = new THREE.Color(color);
    const n = geo.attributes.position.count;
    const all = new Float32Array(n * 3);
    for (let i = 0; i < n; i++) c.toArray(all, i * 3);
    geo.setAttribute('color', new THREE.BufferAttribute(all, 3));
    this.heaps[lit ? 1 : 0].push(geo.index ? geo.toNonIndexed() : geo);
    if (geo.index) geo.dispose();
  }

  /** A box standing on `y`. Nobody ever sees the side it stands on. */
  box(w, h, d, color, x, y, z, lit = false, turn = 0) {
    const geo = new THREE.BoxGeometry(w, h, d);
    // Faces in order: east, west, top, bottom, south, north. The home view never looks from the north.
    const face = [...geo.index.array];
    geo.setIndex(this.south ? [...face.slice(0, 18), ...face.slice(24, 30)] : [...face.slice(0, 18), ...face.slice(24)]);
    if (turn) geo.rotateY(turn);
    this.add(geo, color, x, y + h / 2, z, lit);
  }

  /** A post, a cone or a drum standing on `y`. */
  post(r1, r2, h, color, x, y, z, lit = false, sides = 8) {
    this.add(new THREE.CylinderGeometry(r2, r1, h, sides), color, x, y + h / 2, z, lit);
  }

  ball(r, color, x, y, z, lit = false) {
    this.add(new THREE.SphereGeometry(r, 12, 8), color, x, y, z, lit);
  }

  /** A straight beam between two points. */
  beam(a, b, r, color, lit = false) {
    const from = new THREE.Vector3(...a);
    const to = new THREE.Vector3(...b);
    const way = to.clone().sub(from);
    const geo = new THREE.CylinderGeometry(r, r, way.length(), 5, 1, true);
    geo.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), way.normalize()));
    from.add(to).multiplyScalar(0.5);
    this.add(geo, color, from.x, from.y, from.z, lit);
  }

  meshes(keep) {
    return [this.walls.glow(keep), ...this.walls.meshes(keep), ...this.heaps.map((list, lit) => {
      if (!list.length) return null;
      const out = keep(new THREE.BufferGeometry());
      for (const [name, size] of [['position', 3], ['normal', 3], ['color', 3]]) {
        const all = new Float32Array(list.reduce((n, g) => n + g.attributes[name].array.length, 0));
        let o = 0;
        for (const g of list) { all.set(g.attributes[name].array, o); o += g.attributes[name].array.length; }
        out.setAttribute(name, new THREE.BufferAttribute(all, size));
      }
      for (const g of list) g.dispose();
      const Material = lit ? THREE.MeshBasicMaterial : THREE.MeshLambertMaterial;
      // Boxes have no bottom: their shadow is cast by the faces that look at the light.
      const mesh = new THREE.Mesh(out, keep(new Material({ vertexColors: true, shadowSide: THREE.FrontSide })));
      mesh.castShadow = !lit;
      return mesh;
    })].filter(Boolean);
  }
}

/** The landmark, standing at (x, z) at the far edge of the city. */
export function landmark(kit, kind, x, z, theme, name, town) {
  const at = (dx, y, dz = 0) => [x + dx, y, z + dz];
  const { night } = town;
  /** A piece of building with real windows, `w` wide and `d` deep, its foot at `y`. */
  const wall = (front, w, h, d, dx, y = 0, dz = 0, more = {}) => town.block(x + dx - w / 2, x + dx + w / 2, z + dz - d / 2, z + dz + d / 2, h, { s: front, e: front, y, roof: 'r_gravel', ...more });
  /** Light thrown up a wall, or lying on the ground. */
  const flood = (dx, y, dz, w, h, color = 0xffb060, strength = 0.5, up = true) => { if (night) kit.walls.light(x + dx, y, z + dz, w, h, color, strength, up); };
  const stone = 0xb9b2a2;
  const make = {
    spire() {
      let y = 0;
      for (const [w, h, d, part] of [[50, 34, 38, [0, 0, 1, 0.42]], [38, 74, 30, [0.05, 0.2, 0.95, 1]], [28, 34, 23, [0.1, 0.55, 0.9, 1]], [17, 20, 15, [0.2, 0.7, 0.8, 1]]]) {
        y = wall('t_step', w, h, d, 0, y, 0, { part, tint: 0xfff0dc, rim: 1.4 });
        flood(0, y - 5, d / 2 + 0.8, w * 1.5, 22, 0xffb45a, 0.55);
      }
      kit.post(5, 3.4, 12, 0xd8ccb8, ...at(0, y), false, 10);
      kit.post(3.6, 2.6, 5, 0xffd890, ...at(0, y + 12), night, 10);
      kit.post(1.6, 0.3, 38, 0xe8e2d2, ...at(0, y + 17), false, 6);
      kit.ball(1.6, 0xff3b30, ...at(0, y + 55), true);
      flood(0, y + 14, 6, 60, 60, 0xffb860, 0.5);
    },
    hall() {
      wall('precinct', 38, 26, 44, -19, 0, 0, { tint: 0xfff4e4 });
      wall('precinct', 38, 26, 44, 19, 0, 0, { tint: 0xfff4e4 });
      const y = wall('t_step', 25, 82, 25, 0, 0, 2, { tint: 0xfff4e4 });
      kit.post(6, 6, 0.8, night ? 0xfff2c8 : 0xf4ecd8, ...at(0, y - 9, 14.6), night, 20);
      kit.add(new THREE.CylinderGeometry(5.6, 5.6, 1, 20).rotateX(Math.PI / 2), night ? 0xfff2c8 : 0xf4ecd8, ...at(0, y - 9, 14.8), night);
      kit.box(0.6, 4.4, 0.4, 0x2a2028, ...at(0, y - 9, 15.4)); kit.box(3.4, 0.6, 0.4, 0x2a2028, ...at(1.4, y - 9.3, 15.4));
      kit.post(13, 9, 10, 0x6f9a8c, ...at(0, y), false, 8);
      kit.post(9, 1.4, 20, 0x5f8a7e, ...at(0, y + 10), false, 8);
      kit.post(1.2, 0.8, 12, 0xe8b330, ...at(0, y + 30), false, 6);
      flood(0, 60, 15.6, 50, 90, 0xffb860, 0.45);
    },
    bridge() {
      const ink = theme.ink ?? 0xc2452d;
      for (const dx of [-75, 75]) for (const dz of [-6, 6]) kit.box(6, 112, 5, ink, ...at(dx, 0, dz));
      for (const dx of [-75, 75]) for (const h of [40, 74, 104]) kit.box(5, 5, 14, ink, ...at(dx, h));
      kit.box(330, 4, 16, ink, ...at(0, 26));
      for (const dz of [-7, 7]) {
        let last = null;
        for (let i = -22; i <= 22; i++) {
          const dx = i * 7.5;
          const u = Math.abs(dx) <= 75 ? dx / 75 : (165 - Math.abs(dx)) / 90;
          const h = Math.abs(dx) <= 75 ? 36 + 74 * u * u : 30 + 80 * u * u;
          const p = at(dx, h, dz);
          if (last) kit.beam(last, p, 0.9, ink);
          if (i % 2 === 0) kit.beam(p, at(dx, 30, dz), 0.35, ink);
          last = p;
        }
      }
      for (let i = -10; i <= 10; i++) kit.ball(1.2, 0xffe0a0, ...at(i * 15, 34, 8), true);
    },
    ship() {
      kit.box(120, 12, 24, 0x3b4148, ...at(0, 2, -20));
      kit.box(60, 14, 18, 0xc9c4b6, ...at(-10, 14, -20));
      kit.box(24, 12, 14, 0xe4dfd1, ...at(-16, 28, -20));
      for (const dx of [-26, 0, 24]) kit.post(1.4, 0.6, 60, 0x6a5138, ...at(dx, 26, -20));
      for (let i = 0; i < 9; i++) kit.box(3, 3, 0.8, 0xffe0a0, ...at(-34 + i * 6, 20, -10.6), true);
      kit.beam(at(-60, 14, -20), at(-26, 84, -20), 0.4, 0xffcf7a, true);
      kit.beam(at(-26, 84, -20), at(24, 84, -20), 0.4, 0xffcf7a, true);
      kit.beam(at(24, 84, -20), at(60, 14, -20), 0.4, 0xffcf7a, true);
    },
    obelisk() {
      const geo = new THREE.CylinderGeometry(6, 9, 130, 4);
      kit.add(geo.rotateY(Math.PI / 4), 0xf4efe2, ...at(-50, 65), true);
      kit.post(9, 0.2, 12, 0xffffff, ...at(-50, 130), true, 4);
      make.dome(60);
    },
    dome(dx = 0) {
      for (const s of [-1, 1]) wall('precinct', 40, 21, 34, dx + s * 20, 0, 0, { tint: 0xffffff, rim: 1.4 });
      flood(dx, 40, 19, 80, 60, 0xffd890, 0.5);
      for (let i = 0; i < 9; i++) kit.post(1.3, 1.3, 20, 0xfaf5e8, ...at(dx - 18 + i * 4.5, 1, 20.4));
      kit.post(17, 17, 18, 0xe8e2d2, ...at(dx, 20), false, 16);
      const cap = new THREE.SphereGeometry(18, 18, 9, 0, Math.PI * 2, 0, Math.PI / 2);
      kit.add(cap, theme.snow ? 0xe8b330 : 0xefe9da, ...at(dx, 38));
      kit.post(3, 2, 9, 0xe8b330, ...at(dx, 55), true);
      kit.box(42, 2, 6, 0xf4eee0, ...at(dx, 21, 19));
      for (let i = 0; i < 12; i++) { const a = (i / 12) * Math.PI * 2; kit.box(1.6, 9, 1.6, night ? 0xffd488 : 0x5a5a6a, ...at(dx + Math.cos(a) * 16.6, 24, Math.sin(a) * 16.6), night); }
    },
    lighthouse() {
      for (let i = 0; i < 5; i++) kit.post(11 - i * 1.3, 9.7 - i * 1.3, 18, i % 2 ? 0xd43b2c : 0xf4efe2, ...at(0, i * 18, -14), false, 14);
      kit.post(5, 5, 8, 0xfff2b0, ...at(0, 90, -14), true, 12);
      kit.post(7, 0.4, 8, 0xd43b2c, ...at(0, 98, -14), false, 12);
      kit.box(16, 14, 0.4, 0xfff6c8, ...at(-13, 87, -14), true);
      for (let i = 0; i < 9; i++) kit.post(9 + (i % 3) * 3, 5, 5 + (i % 4) * 2, 0x5b564c, ...at(Math.cos(i * 0.7) * 17, -2, -14 + Math.sin(i * 0.7) * 15), false, 5);
      town.house('t_home', x + 14, x + 28, z - 20, z - 11, { y: 3, h: 6 });
      kit.add(gable(15, 5, 10), 0x7a3a30, ...at(21, 9, -15.5));
      flood(0, 94, -8, 90, 90, 0xfff0b0, 0.8);
    },
    stacks() {
      for (let i = 0; i < 4; i++) wall('warehouse', 30, 24, 40, -45 + i * 30, 0, 0, { e: 'side', tint: 0xd8c0b8 });
      flood(0, 0.5, 26, 150, 40, 0xff8a40, 0.5, false);
      for (let i = 0; i < 6; i++) { kit.add(gable(34, 6, 16).rotateY(Math.PI / 2), 0x55504b, ...at(-50 + i * 20, 24)); kit.box(0.4, 3.4, 28, night ? 0xffa850 : 0x8aa0ac, ...at(-45.6 + i * 20, 25.4), night); }
      [-42, -14, 14, 42].forEach((dx, i) => {
        kit.post(6, 4.4, 88 + (i % 2) * 14, 0x7a5046, ...at(dx, 26, -10), false, 12);
        kit.post(4.7, 4.7, 3, 0xff6a2a, ...at(dx, 112 + (i % 2) * 14, -10), true, 12);
        for (let s = 0; s < 4; s++) kit.ball(5 + s * 2.5, 0x4b4c55, ...at(dx + s * 9, 126 + s * 10 + (i % 2) * 14, -10));
      });
    },
    silos() {
      for (let i = 0; i < 7; i++) {
        kit.post(9, 9, 62, 0xc9bfa8, ...at(-54 + i * 18, 0), false, 14);
        kit.post(9.4, 9.4, 1.5, 0xf4f1e8, ...at(-54 + i * 18, 62), false, 14);
      }
      kit.box(100, 12, 14, 0xa79c84, ...at(-9, 62));
      kit.box(24, 92, 24, 0xb5aa92, ...at(68, 0));
      kit.box(60, 9, 0.8, 0xffb23c, ...at(-10, 78, 7.4), true);
      kit.box(16, 6, 0.8, 0xffcf7a, ...at(68, 78, 12.4), true);
    },
    wheel() {
      const n = 18;
      for (let i = 0; i < n; i++) {
        const [a, b] = [i, i + 1].map((k) => (k / n) * Math.PI * 2);
        const rim = (t, r) => at(Math.cos(t) * r, 66 + Math.sin(t) * r);
        kit.beam(rim(a, 54), rim(b, 54), 1.1, 0x37e0ff, true);
        kit.beam(rim(a, 46), rim(b, 46), 0.6, 0xff3fa4, true);
        kit.beam(at(0, 66), rim(a, 54), 0.35, 0xf4efe2);
        kit.box(5, 5, 6, PAINTS[i % 5], ...at(Math.cos(a) * 58, 61 + Math.sin(a) * 58));
      }
      for (const dx of [-26, 26]) for (const dz of [-9, 9]) kit.beam(at(dx, 0, dz), at(0, 66, dz), 1.5, 0xf4efe2);
      kit.ball(5, 0xffd27a, ...at(0, 66), true);
    },
    track() {
      const oval = (r, w, color, lit, y) => {
        const geo = new THREE.RingGeometry(r, r + w, 40).rotateX(-Math.PI / 2).scale(1.7, 1, 1);
        kit.add(geo, color, ...at(0, y), lit);
      };
      oval(24, 13, 0x77747a, false, 1.6);
      oval(23, 1.2, 0xffffff, true, 1.8);
      oval(37, 1.2, 0xff3b30, true, 1.8);
      kit.box(90, 16, 9, 0x8a8f98, ...at(0, 0, -46));
      kit.box(90, 1.5, 15, 0xe0261d, ...at(0, 22, -46));
      for (const dx of [-62, -20, 20, 62]) {
        kit.post(0.9, 0.9, 52, 0xb8b2a4, ...at(dx, 0, -42));
        kit.box(13, 6, 1.4, 0xfffbe8, ...at(dx, 50, -42), true);
      }
      for (let i = 0; i < 8; i++) kit.box(5, 2, 3, PAINTS[i % 5], ...at(-40 + i * 11, 1.8, i % 2 ? 33 : 28));
    },
    hotels() {
      [[0xffb8c8, 't_deco', 34], [0xb0f0e0, 't_slab', 66], [0xffe8b0, 't_deco', 42], [0xd8c4ff, 't_slab', 54], [0xffc09a, 't_deco', 36], [0xb8e0ff, 't_slab', 74]].forEach(([c, front, h], i) => {
        const dx = -88 + i * 34;
        const y = wall(front, 28, h, 20, dx, 0, i % 2 ? -4 : 2, { tint: new THREE.Color(c).multiplyScalar(1.15).getHex() });
        const neon = [0xff3fa4, 0x37e0ff][i % 2];
        kit.box(2.4, 14, 1.4, neon, ...at(dx, y - 3, i % 2 ? 6.6 : 12.6), true);
        kit.box(29, 0.7, 0.8, neon, ...at(dx, y + 0.6, i % 2 ? 6.4 : 12.4), true);
        flood(dx, y, i % 2 ? 8 : 14, 46, 34, neon, 0.5);
        for (const k of [-10, 10]) town.tree(x + dx + k, z + 21, 1.1, 1);
      });
    },
    boat() {
      kit.box(100, 8, 26, 0xf4efe2, ...at(0, 3, -14));
      for (const [w, h] of [[84, 12], [68, 21], [30, 30]]) {
        kit.box(w, 7, 20, 0xfaf5e8, ...at(-4, h, -14));
        kit.box(w + 3, 1.2, 23, 0xe0261d, ...at(-4, h + 7, -14));
        kit.box(w - 3, 2.6, 0.6, 0xffcf7a, ...at(-4, h + 2, -3.6), true);
      }
      for (const dz of [-20, -8]) kit.post(2, 2, 34, 0x1c1a19, ...at(-34, 28, dz));
      kit.add(new THREE.CylinderGeometry(15, 15, 18, 12).rotateX(Math.PI / 2), 0xc22a20, ...at(58, 14, -14));
    },
    guitar() {
      const lean = (dx, y, r) => kit.add(new THREE.CylinderGeometry(r, r, 5, 22).rotateX(Math.PI / 2), 0xe8862a, ...at(dx, y), true);
      lean(0, 40, 24); lean(0, 72, 18);
      kit.add(new THREE.CylinderGeometry(8, 8, 6, 18).rotateX(Math.PI / 2), 0x241208, ...at(0, 62));
      kit.box(7, 74, 4, 0x5a3015, ...at(0, 88));
      kit.box(12, 18, 4, 0xffd27a, ...at(0, 160), true);
      for (const dx of [-2, 0, 2]) kit.box(0.6, 118, 6.4, 0xfff6d8, ...at(dx, 44), true);
      wall('cinema', 34, 21, 26, -17, 0, 0, { tint: 0xf0c8b0 });
      wall('store', 34, 21, 26, 17, 0, 0, { tint: 0xf0c8b0 });
      flood(0, 60, 8, 120, 130, 0xffa040, 0.5);
    },
    derricks() {
      for (const [dx, s] of [[-52, 0.8], [0, 1.15], [48, 0.9]]) {
        const [w, h] = [17 * s, 100 * s];
        for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) kit.beam(at(dx + a * w, 0, b * w), at(dx, h, 0), 1, 0xb8a88a);
        for (let r = 1; r < 5; r++) {
          const q = w * (1 - r / 5);
          const c = [[-q, -q], [q, -q], [q, q], [-q, q]].map(([a, b]) => at(dx + a, (h * r) / 5, b));
          c.forEach((p, i) => kit.beam(p, c[(i + 1) % 4], 0.6, 0xb8a88a));
        }
        kit.ball(3, 0xff3b30, ...at(dx, h + 2), true);
        kit.post(4, 0.3, 14, 0xff8a2a, ...at(dx + 24 * s, 24 * s), true);
        kit.post(1, 1, 24 * s, 0x5b564c, ...at(dx + 24 * s, 0));
      }
    },
    ball() {
      for (const [dx, dz] of [[0, 0], [7, 5], [-7, 5]]) kit.post(2.4, 2.4, 118, 0xc9c4b6, ...at(dx, 0, dz));
      kit.add(new THREE.IcosahedronGeometry(18, 1), 0xffc45a, ...at(0, 130, 3), true);
      kit.post(12, 12, 4, 0x4d5261, ...at(0, 110, 3), false, 16);
      wall('t_glass', 32, 74, 24, 46, 0, -12);
      wall('t_glass', 28, 52, 24, -44, 0, -12, { part: [0, 0, 1, 0.7] });
      kit.post(20, 20, 3, 0x6a6478, ...at(0, 118, 3), false, 20);
      flood(0, 131, 6, 110, 110, 0xffc45a, 0.8);
    },
    mission() {
      wall('t_side', 76, 26, 30, 0, 0, 0, { tint: 0xffe2b8, roof: 'r_tile' });
      wall('t_side', 30, 38, 6, 0, 0, 15, { tint: 0xfff0d0, rim: 0 });
      flood(0, 20, 20, 90, 60, 0xffb860, 0.6);
      const top = new THREE.CylinderGeometry(15, 15, 6, 20, 1, false, 0, Math.PI).rotateX(Math.PI / 2).rotateZ(Math.PI / 2);
      kit.add(top, 0xe6c898, ...at(0, 38, 15));
      kit.box(9, 16, 1, 0xffb25a, ...at(0, 0, 18.4), true);
      kit.ball(3, 0xe8b330, ...at(0, 44, 18), true);
      for (const dx of [-32, 32]) { wall('t_side', 14, 52, 14, dx, 0, 8, { tint: 0xffe8c4 }); kit.post(8, 1, 9, 0xa8482c, ...at(dx, 52, 8), false, 8); kit.box(8, 8, 15, 0xffd27a, ...at(dx, 40, 8), true); }
    },
    casino() {
      [[-60, 70, 0xffc933, 0xff3fa4], [0, 104, 0xff3fa4, 0x37e0ff], [58, 60, 0x37e0ff, 0xffc933]].forEach(([dx, h, a, b]) => {
        wall('t_slab', 32, h, 26, dx, 0, 0, { tint: 0xf0d8f0 });
        for (const s of [-1, 1]) kit.box(1.2, h, 1.2, s < 0 ? a : b, ...at(dx + s * 16.4, 0, 13.4), true);
        for (let r = 1; r * 26 < h + 20; r++) kit.box(33.4, 1.2, 27.6, r % 2 ? a : b, ...at(dx, Math.min(h, r * 26)), true);
        flood(dx, h, 16, 70, 70, a, 0.6);
        kit.box(8, 30, 3, a, ...at(dx, h), true);
      });
      kit.box(5, 56, 5, 0xf4efe2, ...at(-28, 0, 26));
      kit.add(new THREE.OctahedronGeometry(13), 0xffe08a, ...at(-28, 64, 26), true);
      kit.box(46, 20, 4, 0xe0261d, ...at(24, 0, 28), true);
      kit.box(42, 16, 5, 0xfff6d8, ...at(24, 2, 28), true);
    },
    mesa() {
      for (const [dx, r, h] of [[-46, 34, 62], [34, 46, 44], [84, 20, 74]]) {
        // Layers of rock, each a little narrower and of another red.
        kit.post(r * 1.7, r * 1.02, h * 0.34, 0x9a5836, ...at(dx, -2, -24), false, 11);
        [0xa85a38, 0xc47a4e, 0x9c4e30, 0xcf8658].forEach((c, i) => kit.post(r * (1 - i * 0.05), r * (0.97 - i * 0.05), h * 0.18, c, ...at(dx, h * 0.3 + i * h * 0.18, -24), false, 11));
      }
    },
    balloons() {
      [[-70, 96, 0xe0261d], [-24, 132, 0xffc933], [22, 88, 0x37a0e0], [64, 126, 0xff7ab0], [96, 78, 0x6fcf7a]].forEach(([dx, y, c]) => {
        kit.add(new THREE.SphereGeometry(15, 14, 10).scale(1, 1.15, 1), c, ...at(dx, y, -10), true);
        kit.post(3, 9, 9, c, ...at(dx, y - 23, -10), true);
        kit.box(6, 5, 6, 0x7a5232, ...at(dx, y - 32, -10));
      });
    },
    letters() {
      const c = document.createElement('canvas');
      const text = name.toUpperCase();
      const g = c.getContext('2d', { willReadFrequently: true });
      const font = '900 10px "Libre Franklin", Arial, sans-serif';
      g.font = font;
      c.width = Math.ceil(g.measureText(text).width) + 1; c.height = 9;
      g.font = font;
      g.textBaseline = 'middle';
      g.fillStyle = '#fff';
      g.fillText(text, 0, 5);
      const px = g.getImageData(0, 0, c.width, 9).data;
      const s = 230 / c.width;
      kit.post(165, 62, 70, 0x6a6238, ...at(0, -2, -96), false, 13);
      flood(0, 74, -20, 270, 70, 0xfff0d0, 0.55);
      for (let y = 0; y < 9; y++) for (let i = 0; i < c.width; i++) {
        if (px[(y * c.width + i) * 4 + 3] > 110) kit.box(s, s, 2, 0xfffdf4, ...at(-115 + i * s, 58 + (9 - y) * s, -24 - (9 - y)), true);
      }
      for (let i = 0; i < 12; i++) kit.post(0.7, 0.7, 60, 0x4b4335, ...at(-105 + i * 19, 0, -28));
    },
    cranes() {
      [-66, 0, 62].forEach((dx, i) => {
        const c = 0xf0f0ea;
        for (const a of [-12, 12]) for (const b of [-9, 9]) kit.box(3, 64, 3, c, ...at(dx + a, 0, b));
        kit.box(27, 4, 21, c, ...at(dx, 62));
        kit.beam(at(dx, 66, 30), at(dx, i === 1 ? 108 : 76, -58), 2.2, c);
        kit.beam(at(dx, 66, 0), at(dx, 100, -2), 1.8, c);
        kit.beam(at(dx, 100, -2), at(dx, i === 1 ? 104 : 75, -50), 0.5, c);
        kit.ball(2, 0xff3b30, ...at(dx, 103, -2), true);
        for (let r = 0; r < 3; r++) kit.box(20, 8, 8, PAINTS[(r + i) % 5], ...at(dx, r * 8, 24));
      });
    },
    needle() {
      for (let i = 0; i < 3; i++) {
        const t = (i / 3) * Math.PI * 2;
        kit.beam(at(Math.cos(t) * 20, 0, Math.sin(t) * 20), at(Math.cos(t) * 4, 78, Math.sin(t) * 4), 2, 0xf4efe2);
        kit.beam(at(Math.cos(t) * 4, 78, Math.sin(t) * 4), at(Math.cos(t) * 11, 122, Math.sin(t) * 11), 2, 0xf4efe2);
      }
      kit.post(14, 25, 6, 0xf4efe2, ...at(0, 120), false, 24);
      kit.post(25, 24, 3, 0xffc45a, ...at(0, 126), true, 24);
      kit.post(25, 7, 9, 0xe8862a, ...at(0, 129), false, 24);
      kit.post(1.4, 0.3, 34, 0xf4efe2, ...at(0, 138));
      kit.ball(1.8, 0xff3b30, ...at(0, 173), true);
    },
    temple() {
      wall('t_side', 58, 40, 34, 0, 0, 0, { tint: 0xffffff });
      flood(0, 45, 20, 110, 100, 0xffe0b0, 0.7);
      for (const [dx, h] of [[-26, 74], [0, 96], [26, 74]]) for (const dz of [-14, 14]) {
        wall('t_side', 9, h - 20, 9, dx, 0, dz, { tint: 0xffffff });
        kit.post(6.4, 0.2, 26, 0xf4f1e8, ...at(dx, h - 20, dz), false, 4);
      }
      kit.ball(2.4, 0xffd27a, ...at(0, 104, 14), true);
      for (let i = 0; i < 5; i++) kit.box(4, 18, 0.8, 0xffe9b8, ...at(-18 + i * 9, 10, 17.5), true);
    },
    arch() {
      let last = null;
      for (let i = 0; i <= 26; i++) {
        const u = (i / 26) * 2 - 1;
        const p = at(u * 74, 146 * (1 - (Math.cosh(u * 2.4) - 1) / (Math.cosh(2.4) - 1)));
        if (last) kit.beam(last, p, 4.4 - Math.abs(1 - Math.abs(u)) * 1.8, 0xdfe6ee, true);
        last = p;
      }
    },
    fountain() {
      kit.post(46, 46, 3, 0xb9b2a2, ...at(0, 0), false, 26);
      kit.post(42, 42, 3.6, 0x3fa8e0, ...at(0, 0), true, 26);
      for (let i = 0; i < 12; i++) {
        const t = (i / 12) * Math.PI * 2;
        kit.beam(at(Math.cos(t) * 36, 3, Math.sin(t) * 36), at(Math.cos(t) * 14, 42, Math.sin(t) * 14), 1, 0xbfe9ff, true);
      }
      kit.post(5, 0.6, 72, 0xe4f7ff, ...at(0, 3), true, 10);
      wall('t_step', 24, 84, 22, 82, 0, -8);
      wall('t_glass', 28, 62, 22, -82, 0, -8);
      flood(0, 0.6, 0, 150, 130, 0x50c0ff, 0.5, false);
    },
    star() {
      kit.post(120, 20, 104, theme.hills, ...at(0, 0, -86), false, 7);
      for (let i = 0; i < 10; i++) {
        const [a, b] = [i, i + 1].map((k) => {
          const t = Math.PI / 2 + (k / 10) * Math.PI * 2;
          const r = k % 2 ? 13 : 32;
          return at(Math.cos(t) * r, 62 + Math.sin(t) * r, -20);
        });
        kit.beam(a, b, 1.6, 0xfff2c8, true);
      }
    },
  };
  make[kind]?.();
  // What stands in the water needs a foot; what stands on land, a square with lamps.
  const afloat = ['ship', 'boat', 'bridge', 'lighthouse'].includes(kind);
  if (kind !== 'mesa' && kind !== 'star' && kind !== 'letters' && !(afloat && theme.water)) {
    const [w, d] = [230, 78];
    if (theme.water === 'sea') kit.box(w, 5, d, 0x6a625c, x, -4.4, z + 4);
    for (let i = 0; i < 6; i++) for (const s of [-1, 1]) {
      kit.walls.floor('g_yard', w / 6, d / 2, x - w / 2 + (i + 0.5) * (w / 6), 0.75, z + 4 + (s * d) / 4, theme.land ? 0xf0d0a8 : 0xe0d4cc);
      if (s > 0) { town.lamp(x - w / 2 + (i + 0.5) * (w / 6), z + 4 + d / 2 - 4, 7); town.tree(x - w / 2 + i * (w / 6) + 4, z + d / 2, 1, 0.7); }
    }
  }
}

/** Hills along the horizon, behind the city and beside it. */
export function hills(kit, theme, half, rand) {
  if (!theme.hills) return;
  for (let i = 0; i < 22; i++) {
    const t = Math.PI * (-0.12 + (i / 21) * 1.24);
    const back = i % 2;
    const r = half + (back ? 720 : 520) + rand() * 110;
    const h = (back ? 130 : 56) + rand() * 70;
    const w = 120 + rand() * 80;
    const [x, z] = [Math.cos(t) * r, -Math.sin(t) * r];
    const sides = 7 + (i % 3);
    const turn = rand() * 3;
    const rock = new THREE.CylinderGeometry(w * 0.1, w, h, sides, 2).rotateY(turn).scale(1.25, 1, 1).toNonIndexed();
    rock.computeVertexNormals();
    kit.add(rock, theme.hills, x, h / 2 - 3, z);
    if (!theme.snow) continue;
    const cap = new THREE.CylinderGeometry(w * 0.12, w * 0.48, h * 0.4, sides).rotateY(turn).scale(1.25, 1, 1).toNonIndexed();
    cap.computeVertexNormals();
    kit.add(cap, 0xe4ebf4, x, h * 0.82 - 3, z);
  }
}
