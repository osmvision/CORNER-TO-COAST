// What makes one city different from the next: its water, its hills, its trees, one landmark, and
// the low buildings of the places a player can walk into. All of it ends up in two meshes.
import * as THREE from 'three';
import { Walls, propGeometry } from '/js/brick.js';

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
/** Brick, sandstone, stucco or concrete: the walls of a city. */
const BRICK = ['boston', 'philly', 'baltimore', 'providence', 'buffalo', 'newark', 'stlouis', 'cincinnati', 'milwaukee', 'louisville', 'birmingham', 'pittsburgh'];
const STUCCO = ['miami', 'tampa', 'neworleans', 'sandiego', 'la', 'sf'];
export function themeOf(id) {
  const t = THEMES[id] ?? T(null, 'tree', 'spire');
  const walls = STUCCO.includes(id) ? [0xd9a08c, 0xd8c48e, 0x8fbfb4, 0xc9a3c4]
    : t.land ? [0xc48a5c, 0xb8794a, 0xd1a877]
    : BRICK.includes(id) ? [0x9c5140, 0x7f4438, 0xa8765a]
    : t.snow ? [0x8a94a8, 0xa3a9b5, 0x7c8596] : [0x8a8f9e, 0x9a8f80, 0x74809a];
  return { ...t, walls };
}

/** Collects simple shapes, then draws them all in two calls: lit by the street, or glowing. The walls are a third. */
export class Kit {
  constructor(night = false) {
    this.heaps = [[], []];
    this.walls = new Walls(night);
  }

  /** A car, a lamp or a tree from the open kits, standing on `y`. */
  prop(name, x, y, z, turn = 0, scale = 1, tint = null) {
    const geo = propGeometry(name).clone();
    if (scale !== 1) geo.scale(scale, scale, scale);
    if (turn) geo.rotateY(turn);
    geo.translate(x, y, z);
    if (tint !== null) {
      const c = new THREE.Color(tint);
      const at = geo.attributes.color;
      for (let i = 0; i < at.count; i++) at.setXYZ(i, at.getX(i) * c.r, at.getY(i) * c.g, at.getZ(i) * c.b);
    }
    this.heaps[0].push(geo);
  }

  add(geo, color, x, y, z, lit = false) {
    geo.translate(x, y, z);
    const c = new THREE.Color(color);
    const n = geo.attributes.position.count;
    const all = new Float32Array(n * 3);
    for (let i = 0; i < n; i++) c.toArray(all, i * 3);
    geo.setAttribute('color', new THREE.BufferAttribute(all, 3));
    this.heaps[lit ? 1 : 0].push(geo.index ? geo.toNonIndexed() : geo);
    if (geo.index) geo.dispose();
  }

  /** A box standing on `y`. */
  box(w, h, d, color, x, y, z, lit = false, turn = 0) {
    const geo = new THREE.BoxGeometry(w, h, d);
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
    const geo = new THREE.CylinderGeometry(r, r, way.length(), 5);
    geo.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), way.normalize()));
    from.add(to).multiplyScalar(0.5);
    this.add(geo, color, from.x, from.y, from.z, lit);
  }

  meshes(keep) {
    return [this.walls.mesh(keep), ...this.heaps.map((list, lit) => {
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
      const mesh = new THREE.Mesh(out, keep(new Material({ vertexColors: true })));
      mesh.castShadow = !lit;
      return mesh;
    })].filter(Boolean);
  }
}

const WARM = 0xffcf7a;
/** The paint of the cars of 1980. */
export const PAINTS = [0xb8463a, 0x4f7f9c, 0xe6dfcc, 0x5f7a4c, 0xc98a3a, 0x7a5236, 0x9aa3a8, 0x3d4a63];
const FRUIT = [0xc9402f, 0xe0a52e, 0x7a9f3f, 0xd9782a, 0x8a4a7a];

/** The building of one place, on its block. Its front looks at the street in front of it. */
export function building(kit, kind, x, z, y = 1.2) {
  const w = kit.walls;
  const k = {
    box: (bw, h, d, c, dx, dy, dz, lit) => kit.box(bw, h, d, c, x + dx, y + dy, z + dz, lit),
    post: (r1, r2, h, c, dx, dy, dz, lit, n) => kit.post(r1, r2, h, c, x + dx, y + dy, z + dz, lit, n),
    ball: (r, c, dx, dy, dz, lit) => kit.ball(r, c, x + dx, y + dy, z + dz, lit),
    house: (name, bw, d, dx, dz, more) => w.house(name, bw, d, x + dx, y, z + dz, more),
    sign: (name, bw, dx, dy, dz) => w.sign(name, bw, x + dx, y + dy, z + dz),
    awning: (name, bw, dx, dy, dz) => w.awning(name, bw, 4, 1.7, x + dx, y + dy, z + dz),
    prop: (name, dx, dz, turn, scale, tint) => kit.prop(name, x + dx, y, z + dz, turn, scale, tint),
    car: (i, dx, dz, turn = 0) => kit.prop(i < 0 ? 'police' : 'sedan', x + dx, y, z + dz, turn, 1, i < 0 ? null : PAINTS[i % PAINTS.length]),
  };
  const crates = (n, dx, dz) => {
    for (let i = 0; i < n; i++) {
      k.box(2.6, 1.3, 2.2, 0x9a774a, dx + i * 3, 0, dz);
      k.box(2.2, 0.6, 1.8, FRUIT[i % 5], dx + i * 3, 1.3, dz);
    }
  };
  const make = {
    bar() {
      const h = k.house('store', 23, 16, -6, -6, { tint: 0xd9b0a0 });
      k.house('narrow', 11.4, 16, 12, -6);
      k.sign('s_bar', 14, -6, h * 0.46, 2.6);
      k.car(0, -13, 12, Math.PI / 2);
      k.car(2, 2, 12, Math.PI / 2);
    },
    garage() {
      const h = k.house('garage', 34, 17, 0, -6);
      k.sign('s_auto', 22, 0, h, 1);
      [[1, -13, 0.2], [4, -4, -0.1], [6, 5, 0.15], [3, 14, -0.2]].forEach(([i, dx, t]) => k.car(i, dx, 10, t));
      k.prop('dumpster', 16, 16, 0.3);
    },
    numbers() {
      const h = k.house('store', 24, 16, 0, -6, { tint: 0xc8d8c0 });
      k.sign('s_news', 19, 0, h * 0.44, 2.8);
      k.awning('aw_gold', 21, 0, h * 0.44, 2);
      for (const dx of [-8, -5]) k.box(2, 3.4, 1.8, 0x2f5f8f, dx, 0, 8);
    },
    docks() {
      const h = k.house('warehouse', 34, 14, 0, -11);
      k.sign('s_pier', 14, -8, h - 1, -3.4);
      const tints = [0xb0503a, 0x4a8096, 0xc9973a, 0x6a8a5a, 0x9a9a94];
      [[-10, 0, 3], [-10, 5, 3], [2, 0, 4], [-10, 0, 10], [2, 0, 11], [2, 5, 4]].forEach(([dx, dy, dz], i) => {
        w.box(11, 5, 5.4, x + dx, y + dy, z + dz, { front: 'm_box', top: 'm_box', tint: tints[i % 5] });
      });
      for (const dz of [-1, 13]) k.beam([13, 0, dz], [13, 30, 6]);
      k.beam([13, 30, 6], [-6, 34, 6]);
      k.beam([13, 0, 6], [13, 34, 6]);
      k.box(4, 4, 4, 0xd9762f, 13, 20, 6);
      k.box(0.3, 14, 0.3, 0x33302c, -5, 20, 6);
    },
    gym() {
      const h = k.house('f_ware', 27, 17, -4, -6);
      k.sign('s_gym', 19, -4, h, 1.6);
      k.car(5, 14, 6);
      k.prop('dumpster', 14, -8, Math.PI / 2);
    },
    pawn() {
      k.house('pawn', 24, 17, -5, -6);
      k.house('narrow', 11.4, 17, 13, -6);
      k.sign('s_pawn', 21, -5, 5.6, 2.9);
      k.post(0.3, 0.3, 6, 0x3a3029, -16, 13, 4);
      for (const [dx, dy] of [[-17.6, 12.4], [-14.4, 12.4], [-16, 9.8]]) k.ball(1.7, 0xffc933, dx, dy, 4.4, true);
    },
    wash() {
      const h = k.house('laundry', 27, 16, 0, -6);
      k.sign('s_suds', 21, 0, h * 0.44, 2.6);
      k.awning('aw_blue', 25, 0, h * 0.43, 2);
      k.prop('watertower', 7, -8, 0.4, 0.8);
    },
    club() {
      const h = k.house('cinema', 32, 17, 0, -6, { tint: 0xc9a8d8 });
      k.sign('s_club', 24, 0, h * 0.4, 3);
      for (const dy of [h * 0.72, h + 0.2]) k.box(32.6, 0.6, 0.6, 0xff3fa4, 0, dy, 2.9, true);
      k.box(5, 0.3, 12, 0x9c1f2e, 0, 0, 9);
      k.car(7, -12, 13, Math.PI / 2);
    },
    boss() {
      w.box(36, 3, 27, x, y, z - 3, { front: 'm_concrete', top: 'm_concrete' });
      w.house('boss', 26, 17, x, y + 3, z - 6, { roof: 1 });
      for (let i = 0; i < 3; i++) w.box(7, 1, 1.6, x, y + 2 - i, z + 11 + i * 1.5, { front: 'm_concrete', top: 'm_concrete' });
      for (const dx of [-14, 14]) kit.prop('tree1', x + dx, y + 3, z + 5, dx, 0.8);
      k.box(27, 0.8, 0.8, 0xe8b330, 0, 9.4, 2.9);
      k.car(7, -12, 17, Math.PI / 2);
      k.car(7, 12, 17, Math.PI / 2);
    },
    store() {
      const h = k.house('store', 25, 16, 0, -6);
      k.sign('s_pops', 20, 0, h * 0.45, 2.6);
      k.awning('aw_red', 23, 0, h * 0.44, 2);
      crates(4, -10, 7.4);
      crates(2, 5, 7.4);
    },
    precinct() {
      const h = k.house('precinct', 33, 18, 0, -7);
      k.sign('s_police', 17, 0, h * 0.36, 2.8);
      for (const dx of [-5.4, 5.4]) {
        k.post(0.3, 0.3, 5, 0x3a3f45, dx, 0, 5);
        k.ball(1.2, 0x4a8bff, dx, 5.8, 5, true);
      }
      k.post(0.25, 0.25, 11, 0xd5d9de, -13, h, -2);
      k.box(6, 3.4, 0.2, 0x2a4f9f, -10, h + 7, -2);
      k.car(-1, -11, 13, Math.PI / 2);
      k.car(-1, 9, 13, Math.PI / 2);
    },
  };
  k.beam = (a, b) => kit.beam([x + a[0], y + a[1], z + a[2]], [x + b[0], y + b[1], z + b[2]], 0.7, 0xd9762f);
  (make[kind] ?? make.bar)();
}

/** The landmark, standing at (x, z) at the far edge of the city. */
function landmark(kit, kind, x, z, theme, name) {
  const at = (dx, y, dz = 0) => [x + dx, y, z + dz];
  const stone = 0xb9b2a2;
  const make = {
    spire() {
      kit.box(34, 90, 30, 0x4d5261, ...at(0, 0));
      kit.box(24, 40, 21, 0x5b6172, ...at(0, 90));
      kit.box(14, 22, 13, 0x6a7184, ...at(0, 130));
      kit.post(3, 0.4, 40, 0xe8e2d2, ...at(0, 152));
      for (const h of [90, 130, 152]) kit.box(h === 90 ? 35 : h === 130 ? 25 : 15, 1.6, h === 90 ? 31 : h === 130 ? 22 : 14, 0xffd27a, ...at(0, h), true);
      for (let i = 0; i < 9; i++) kit.box(30, 1.6, 0.8, 0xffcf7a, ...at(0, 10 + i * 9, 15.4), true);
      kit.ball(1.8, 0xff3b30, ...at(0, 193), true);
    },
    hall() {
      kit.box(70, 34, 50, stone, ...at(0, 0));
      kit.box(24, 80, 24, stone, ...at(0, 34));
      kit.post(14, 8, 22, 0x6f8f86, ...at(0, 114));
      kit.post(1.6, 1, 14, 0xe8b330, ...at(0, 136));
      kit.ball(5, 0xfff2c8, ...at(0, 100, 12), true);
      for (let i = 0; i < 7; i++) kit.box(5, 16, 0.8, 0xffcf7a, ...at(-27 + i * 9, 8, 25.4), true);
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
      kit.box(80, 20, 34, 0xd9d3c4, ...at(dx, 0));
      for (let i = 0; i < 9; i++) kit.post(1.6, 1.6, 18, 0xfaf5e8, ...at(dx - 34 + i * 8.5, 1, 19));
      kit.post(17, 17, 18, 0xe8e2d2, ...at(dx, 20), false, 16);
      const cap = new THREE.SphereGeometry(18, 18, 9, 0, Math.PI * 2, 0, Math.PI / 2);
      kit.add(cap, theme.snow ? 0xe8b330 : 0xefe9da, ...at(dx, 38));
      kit.post(3, 2, 9, 0xe8b330, ...at(dx, 55), true);
      kit.box(60, 5, 0.8, 0xffcf7a, ...at(dx, 7, 17.4), true);
    },
    lighthouse() {
      for (let i = 0; i < 5; i++) kit.post(11 - i * 1.3, 9.7 - i * 1.3, 18, i % 2 ? 0xd43b2c : 0xf4efe2, ...at(0, i * 18, -14), false, 14);
      kit.post(5, 5, 8, 0xfff2b0, ...at(0, 90, -14), true, 12);
      kit.post(7, 0.4, 8, 0xd43b2c, ...at(0, 98, -14), false, 12);
      kit.box(16, 14, 0.4, 0xfff6c8, ...at(-13, 87, -14), true);
      kit.box(44, 6, 40, 0x5b564c, ...at(0, -3, -14));
    },
    stacks() {
      kit.box(120, 26, 40, 0x3f3a38, ...at(0, 0));
      for (let i = 0; i < 6; i++) kit.add(new THREE.CylinderGeometry(0.1, 14, 10, 4).rotateY(Math.PI / 4), 0x55504b, ...at(-50 + i * 20, 31));
      [-42, -14, 14, 42].forEach((dx, i) => {
        kit.post(6, 4.4, 88 + (i % 2) * 14, 0x7a5046, ...at(dx, 26, -10), false, 12);
        kit.post(4.7, 4.7, 3, 0xff6a2a, ...at(dx, 112 + (i % 2) * 14, -10), true, 12);
        for (let s = 0; s < 4; s++) kit.ball(5 + s * 2.5, 0x4b4c55, ...at(dx + s * 9, 126 + s * 10 + (i % 2) * 14, -10));
      });
      for (let i = 0; i < 14; i++) kit.box(5, 9, 0.8, 0xff9a3c, ...at(-55 + i * 8.5, 7, 20.4), true);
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
      [0xf7a8b8, 0x9fe0d0, 0xffe0a0, 0xc9b6f0, 0xffb38a].forEach((c, i) => {
        const h = 42 + ((i * 17) % 30);
        kit.box(26, h, 18, c, ...at(-68 + i * 34, 0));
        kit.box(4, h + 14, 2, [0xff3fa4, 0x37e0ff][i % 2], ...at(-68 + i * 34, 0, 10), true);
        for (let r = 0; r * 9 + 12 < h; r++) kit.box(27, 1, 19, [0x37e0ff, 0xff3fa4][i % 2], ...at(-68 + i * 34, 9 + r * 9), true);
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
      kit.box(60, 16, 26, 0x4a3226, ...at(0, 0));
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
      kit.box(70, 36, 24, 0x6a8fb0, ...at(48, 0, -10));
    },
    mission() {
      kit.box(76, 26, 30, 0xd9b98a, ...at(0, 0));
      kit.box(30, 38, 6, 0xe6c898, ...at(0, 0, 15));
      const top = new THREE.CylinderGeometry(15, 15, 6, 20, 1, false, 0, Math.PI).rotateX(Math.PI / 2).rotateZ(Math.PI / 2);
      kit.add(top, 0xe6c898, ...at(0, 38, 15));
      kit.box(9, 16, 1, 0xffb25a, ...at(0, 0, 18.4), true);
      kit.ball(3, 0xe8b330, ...at(0, 44, 18), true);
      for (const dx of [-32, 32]) { kit.box(14, 52, 14, 0xd9b98a, ...at(dx, 0, 8)); kit.box(8, 8, 15, 0xffd27a, ...at(dx, 40, 8), true); }
    },
    casino() {
      [[-60, 70, 0xffc933, 0xff3fa4], [0, 104, 0xff3fa4, 0x37e0ff], [58, 60, 0x37e0ff, 0xffc933]].forEach(([dx, h, a, b]) => {
        kit.box(30, h, 26, 0x33203a, ...at(dx, 0));
        for (let r = 0; r * 10 < h; r++) kit.box(31, 1.8, 27, r % 2 ? a : b, ...at(dx, 4 + r * 10), true);
        kit.box(8, 30, 3, a, ...at(dx, h), true);
      });
      kit.box(5, 56, 5, 0xf4efe2, ...at(-28, 0, 26));
      kit.add(new THREE.OctahedronGeometry(13), 0xffe08a, ...at(-28, 64, 26), true);
      kit.box(46, 20, 4, 0xe0261d, ...at(24, 0, 28), true);
      kit.box(42, 16, 5, 0xfff6d8, ...at(24, 2, 28), true);
    },
    mesa() {
      for (const [dx, r, h] of [[-46, 34, 62], [34, 46, 44], [84, 20, 74]]) {
        kit.post(r, r * 0.72, h, 0x9c5232, ...at(dx, 0, -24), false, 9);
        kit.post(r * 0.74, r * 0.7, 6, 0xc4744a, ...at(dx, h, -24), false, 9);
      }
      kit.ball(17, 0xffc06a, ...at(-2, 112, -60), true);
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
      const n = text.length;
      c.width = n * 7; c.height = 9;
      const g = c.getContext('2d', { willReadFrequently: true });
      g.font = '900 10px "Libre Franklin", Arial, sans-serif';
      g.textBaseline = 'middle';
      g.fillStyle = '#fff';
      g.fillText(text, 0, 5);
      const px = g.getImageData(0, 0, c.width, 9).data;
      const s = 230 / c.width;
      kit.post(150, 60, 66, theme.hills, ...at(0, 0, -96), false, 11);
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
      kit.box(58, 40, 34, 0xd9d6cf, ...at(0, 0));
      for (const [dx, h] of [[-26, 74], [0, 96], [26, 74]]) for (const dz of [-14, 14]) {
        kit.box(9, h - 20, 9, 0xe8e5de, ...at(dx, 0, dz));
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
      kit.box(20, 86, 20, 0x8a7f6b, ...at(82, 0));
      kit.box(21, 6, 21, 0xffcf7a, ...at(82, 78), true);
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
}

/** Everything around the blocks. `half` is where the grid ends, `lots` where trees may stand. */
export function surroundings(kit, theme, { half, name, rand, lots }) {
  const shore = -half - 74;
  landmark(kit, theme.mark, -half * 0.22, shore, theme, name);
  if (theme.hills) {
    for (let i = 0; i < 13; i++) {
      const t = Math.PI * (0.62 + (i / 12) * 0.95);
      const r = half + 190 + rand() * 70;
      const h = 50 + rand() * 85;
      const w = 80 + rand() * 60;
      const [x, z] = [Math.cos(t) * r, -Math.sin(t) * r * 0.9];
      kit.post(w, w * 0.12, h, theme.hills, x, -2, z, false, 6);
      if (theme.snow && h > 80) kit.post(w * 0.34, w * 0.1, h * 0.25, 0xeef2f7, x, h * 0.75 - 1, z, false, 6);
    }
  }
  for (const [x, z] of theme.trees ? lots : []) {
    const s = 0.8 + rand() * 0.5;
    if (theme.trees === 'palm') {
      kit.post(0.8, 0.5, 13 * s, 0x7a5c3c, x, 1, z, false, 5);
      for (let i = 0; i < 5; i++) {
        const t = (i / 5) * Math.PI * 2 + rand();
        kit.beam([x, 13 * s + 1, z], [x + Math.cos(t) * 5, 11 * s + 1, z + Math.sin(t) * 5], 0.7, 0x4f9a4a);
      }
    } else if (theme.trees === 'cactus') {
      kit.post(1.1, 0.9, 9 * s, 0x5d8f4a, x, 1, z, false, 6);
      kit.box(5, 1.4, 1.4, 0x5d8f4a, x, 5 * s, z);
      kit.box(1.4, 4, 1.4, 0x5d8f4a, x + 2.4, 5 * s, z);
    } else if (theme.trees === 'pine') {
      kit.post(3.4, 0.2, 13 * s, theme.snow ? 0xc9d8d2 : 0x2f6b45, x, 2, z, false, 6);
    } else {
      kit.prop(`tree${Math.floor(rand() * 3)}`, x, 1, z, rand() * 6, s);
    }
  }
}
