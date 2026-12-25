// The buildings a player can walk into, or read about: each stands on a block of its own.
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
