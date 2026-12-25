// The buildings a player can walk into, or read about: each stands on a block of its own.
import * as THREE from 'three';
import { lot } from '/js/dress.js';

export { PAINTS } from '/js/dress.js';

/** Gold Star: a window full of other people's things, three balls, and the star. */
export function pawn(k) {
  const h = k.house('pawn', 24, 15, -6.4, 4);
  const side = k.house('f_tan', 12, 14, 12.4, 3, { wet: 0.2 });
  k.sign('s_pawn', 17.8, -6.5, 6.4, 4.4);
  k.roofNeon('n_star', 13.5, -7.4, h, 0.6, 0xffb52e, 1);
  k.neon('n_loans', 3.7, 5.2, 5.6, 6);
  k.box(3.9, 13.4, 0.5, 0x17131c, 5.2, 5.4, 5.5);
  k.halo(5.2, 12, 5.2, 11, 19, 0xff6a2a, 0.36);
  k.pool(-6, 8.4, 34, 13, 0xffb040, 0.85);
  // The balls hang from an iron arm, as they have for five hundred years.
  const [bx, by, bz] = [-17.8, 13.6, 7.4];
  k.beam([bx, by, 4], [bx, by, bz + 1.6], 0.2, 0x2b2730);
  k.box(4.6, 0.3, 0.3, 0x2b2730, bx, by - 0.2, bz);
  for (const [dx, drop] of [[-1.8, 1.7], [1.8, 1.7], [0, 3.8]]) {
    k.box(0.14, drop, 0.14, 0x2b2730, bx + dx, by - drop, bz);
    k.ball(1.25, 0xe0a02a, bx + dx, by - drop - 0.6, bz);
    k.spark(bx + dx - 0.4, by - drop - 0.2, bz + 1.2, 0.8, 0xffe2a0);
  }
  k.halo(bx, by - 2.6, bz + 0.6, 8, 8, 0xffb52e, 0.3);
  // What did not fit in the window.
  for (const [dx, dy, s] of [[-15.6, 0, 1], [-13.4, 0, 1.15], [-14.6, 2, 0.9]]) {
    k.box(2 * s, 1.7 * s, 1.5 * s, 0x5a3b2a, dx, dy, 6.6);
    k.box(1.4 * s, 1.1 * s, 0.1, 0x9fd4ff, dx - 0.15, dy + 0.3 * s, 6.6 + 0.78 * s, true);
  }
  k.boombox(-10.4, 0, 6.6, 0.9);
  k.boombox(-10.2, 1.8, 6.5, 0.7);
  k.person(1, -4, 7.4, { turn: 0.6 });
  k.person(2, 1.4, 8, { turn: -0.8 });
  k.hut(-0.4, h, -6);
  k.fan(-15.4, h, -6);
  k.coop(12.6, side, -5);
  k.aerial(9.6, side, -1);
}

/** Workshops with three doors; `cab`: the one with a car on its roof the size of a room. */
export function garage(k, cab = false) {
  const h = k.house('garage', 33, 15, -1, 1.6);
  if (cab) {
    k.stone(21, 0.9, 9.4, -4, h, -4.6, 0x8d8391);
    k.shown('taxi', -4, h + 0.9, -4.8, Math.PI / 2, 2.75, 1.08);
    k.wall(23, 3.7, 0.9, -4, h - 0.7, 3.1, { front: 's_cab', side: 'm_white', top: 'm_white', tint: 0xffffff, roof: 0.5 });
    k.bulbs([-15.4, h + 3.2, 3.8], [7.4, h + 3.2, 3.8], 22, 0xffd24a, 0.8);
    k.bulbs([-15.4, h - 0.8, 3.8], [7.4, h - 0.8, 3.8], 22, 0xffd24a, 0.8, 1, 1);
    k.box(2.6, 1, 1.7, 0xfff2b0, -4, h + 8.3, -4.8, true);
    k.halo(-4, h + 4, 1.4, 34, 20, 0xffb52e, 0.42);
    k.pool(-4, -3, 28, 16, 0xffb52e, 0.55, h + 0.95);
    [[-14.4, 0.16], [-9.2, 0.16], [9.6, -0.16], [14.4, -0.16]].forEach(([dx, t]) => k.shown('taxi', dx, 0, 7.4, t, 1.12, 1.1));
    k.shown('taxi', 0.4, 0, 8.6, -0.05, 1.12, 1.2);
  } else {
    k.sign('s_auto', 22, -2, h - 0.6, 3.1);
    [[1, -13, 0.2], [4, -5, -0.1], [6, 5, 0.15], [3, 13.6, -0.2]].forEach(([i, dx, t]) => k.car(i, dx, 8.6, t));
    k.fan(-6, h, -6, 1.2);
  }
  k.pool(-1, 5, 14, 14, 0xffa83a, 0.9);
  for (const dx of [-11.3, 9.3]) k.pool(dx, 4.6, 12, 9, 0xffb050, 0.45);
  // The pump, under its own light.
  k.stone(3.4, 0.5, 2.4, 18, 0, 5.6);
  k.box(1.7, 4, 1.3, 0xc9281f, 18, 0.5, 5.6);
  k.box(1.2, 1.1, 0.1, 0xfff4dc, 18, 2.9, 6.3, true);
  k.ball(0.95, 0xfff4dc, 18, 5.4, 5.6, true);
  k.spark(18, 5.4, 6.4, 2.6, 0xffe2b0);
  k.tyres(17.2, 1.6, 5);
  k.tyres(-18.4, 3.4, 4);
  k.tyres(-18.2, 5.6, 3);
  k.hut(11.6, h, -8);
  k.fan(8.6, h, -2.4);
  k.person(3, 4.2, 4.6, { turn: 0.3 });
  k.person(5, -4.6, 5, { turn: 1.2 });
}

/** The loading dock: trucks backed to their doors, boxes of the sea in the yard, the crane that lifts them. */
export function docks(k) {
  const h = k.house('warehouse', 27, 13, 5.4, -4.4, { wet: 0.4 });
  const tints = [0xe0522f, 0x3fa0b8, 0xf0b03a, 0x7fb05a, 0xc9c2cd];
  // A roof in teeth, glass on the side of the street.
  for (let i = 0; i < 4; i++) {
    const dx = -4.6 + i * 6.6;
    k.wall(6, 2.6, 4, dx, h, -8, { front: 'm_concrete', top: 'm_concrete', tint: 0x9d8f96 });
    k.box(5.2, 1.7, 0.12, 0xffc27a, dx, h + 0.4, -5.95, true);
    for (const e of [-1.7, 0, 1.7]) k.box(0.18, 1.7, 0.2, 0x3a3038, dx + e, h + 0.4, -5.9);
  }
  k.sign('s_pier', 12, 5.4, h - 0.7, -2.9);
  for (const dx of [-4.6, 9.6]) {
    // A truck, its back to the door.
    const c = dx < 0 ? 0xe4ddd0 : 0x4f8fa0;
    k.box(3.8, 4.2, 7, c, dx, 1, 0.4);
    k.box(3.4, 0.7, 7, 0x2a2630, dx, 0.4, 0.4);
    k.box(3.5, 2.8, 2.4, dx < 0 ? 0xc8392a : 0xe0a83a, dx, 0.6, 5.2);
    k.box(2.9, 1.1, 0.1, 0x27303c, dx, 2, 6.42);
    for (const e of [-1.1, 1.1]) k.spark(dx + e, 1.5, 6.6, 0.9, 0xfff0c0);
    for (const e of [-1.8, 1.8]) for (const dz of [-1.6, 5]) k.box(0.5, 1.5, 1.5, 0x18151d, dx + e, 0, dz);
  }
  k.pool(2, 0, 11, 13, 0xffa84a, 0.95);
  k.pallet(1, 1.2);
  k.pallet(3.6, 4.4, 0xc9973a, 2.2);
  k.pallet(16.4, 2.2, 0x9a6a44, 3.4);
  k.drum(14.4, 5.4);
  k.drum(16.2, 5.8, 0xc8392a);
  k.drum(15.4, 7.2, 0xe0a83a);
  // The boxes, and the crane astride them.
  [[-14, 0, -4], [-14, 4.6, -4], [-14, 0, 1.4], [-14, 4.6, 1.4], [-14, 9.2, -4], [-14, 0, 6.8]].forEach(([dx, dy, dz], i) => {
    k.wall(9.4, 4.5, 5, dx, dy, dz, { front: 'm_box', top: 'm_box', tint: tints[i % 5], roof: 0.9 });
  });
  const [cl, cr, top, ink] = [-19.4, -8.4, 21, 0xd9771c];
  for (const dx of [cl, cr]) {
    for (const dz of [-8, 9]) k.beam([dx, 0, dz], [dx, top, dz * 0.7], 0.42, ink, true);
    for (const u of [0.32, 0.64]) k.beam([dx, top * u, -8 + 2.4 * u], [dx, top * (u + 0.3), 9 - 2.7 * u], 0.22, 0xb55f14, true);
    k.box(0.9, 1.1, 15, 0xb55f14, dx, top, 0.4, true);
  }
  for (const dz of [-5.6, 6.3]) k.box(cr - cl + 8, 1.3, 0.8, ink, (cl + cr) / 2, top + 0.6, dz, true);
  for (let i = 0; i < 6; i++) k.beam([cl - 3 + i * 3, top + 0.7, 6.4], [cl - 1.5 + i * 3, top + 1.8, 6.4], 0.2, 0xffc46a);
  k.box(2.8, 2, 3, 0xe8e2d6, -13.6, top - 2.2, 4);
  k.box(2.2, 1, 0.12, 0xffe2a0, -13.6, top - 1.7, 5.6, true);
  for (const e of [-1.6, 1.6]) k.box(0.14, 6, 0.14, 0x1f1b22, -13.6 + e, top - 8, 2);
  k.wall(8.4, 3.6, 4.4, -13.6, top - 11.4, 2, { front: 'm_box', top: 'm_box', tint: 0xe0a83a, roof: 0.9 });
  for (const dx of [cl, cr]) k.spark(dx, top + 2, 6.4, 1.1, 0xff4a3a);
  k.pool(-13.6, 6, 18, 14, 0xffa53a, 0.7);
  k.lamp(18.8, 9, 7.4, -1);
  k.person(5, 1.6, 5.4, { turn: 0.5 });
  k.person(0, 11.8, 8, { turn: -1.4 });
  k.tank(15.6, h, -12.6, 0.8);
}

/** The building of one place, on its block. Its front looks at the street in front of it. */
export function building(kit, kind, x, z, y = 1.2) {
  const k = lot(kit, x, y, z);
  const make = {
    bar() {
      const h = k.house('store', 23, 15, -7, 4, { tint: 0xe0b8ac });
      const side = k.house('narrow', 12, 15, 11.6, 4);
      k.awning('aw_red', 22.4, -7, 6.2, 4, 2.6, 1.1);
      k.garland([-18, 5.4, 6.6], [4, 5.4, 6.6], 9, 0.5, 0xff8a5a);
      k.roofNeon('n_bar', 15, -7, h, 1, 0xff4a3a);
      k.pool(-7, 8, 28, 13, 0xff4a30, 0.7);
      k.halo(-7, 7, 4.6, 26, 14, 0xff4a30, 0.35);
      k.car(0, -13, 13, Math.PI / 2);
      k.car(2, 2, 13, Math.PI / 2);
      k.person(0, -10, 6.4, { turn: 0.5 });
      k.person(4, -3, 6.8, { turn: -0.6 });
      k.hut(0, h, -5);
      k.fan(-15, h, -5);
      k.aerial(9, side, -3);
      k.tank(13, side, -5, 0.9);
    },
    garage: () => garage(k),
    numbers() {
      const h = k.house('store', 25, 15, -6, 4, { tint: 0xd0e0c8 });
      const side = k.house('f_tan', 11.6, 14, 12.6, 3);
      k.sign('s_news', 19, -6, 6.4, 4.6);
      k.awning('aw_gold', 24, -6, 6.2, 4, 4.2);
      k.pool(-6, 8, 30, 13, 0xffc050, 0.7);
      for (const dx of [-15, -12.4]) { k.box(2, 3.2, 1.6, 0x2f6fae, dx, 0, 8); k.box(1.5, 1.3, 0.1, 0xf2ead8, dx, 1.6, 8.85); }
      k.phone(3, 7.4);
      k.person(2, -8, 7.4, { turn: 0.4 });
      k.person(5, -5.6, 7.8, { turn: -1 });
      k.hut(0, h, -5);
      k.line(-17, -6, h, -4, 2);
      k.coop(12, side, -5);
    },
    docks: () => docks(k),
    gym() {
      const h = k.house('f_ware', 27, 16, -5, 4);
      const side = k.house('f_low', 12, 14, 13, 3);
      k.roofNeon('n_gym', 19, -5, h, 1.6, 0xff5a3a);
      k.pool(-5, 7.6, 26, 11, 0xffb060, 0.6);
      k.car(5, 13, 9, 0.2);
      k.person(1, -9, 6.8, { turn: 0.7 });
      k.prop('dumpster', 4.6, 7, 0);
      k.hut(2, h, -6);
      k.fan(-13, h, -5, 1.2);
      k.aerial(12, side, -4);
    },
    pawn: () => pawn(k),
    // Seen from three streets away: blue light, round doors, and somebody's sheets on the roof.
    wash() {
      const h = k.house('laundry', 27, 15, -5, 4, { wet: 0.42 });
      const side = k.house('brown4', 10.4, 14, 14, 3, { wet: 0.2 });
      k.sign('s_suds', 17, -5, 6.4, 4.4);
      k.awning('aw_blue', 26.4, -5, 6.3, 4, 2, 0.8);
      k.roofNeon('n_suds', 17, -5, h, 1.2, 0x38b8ff);
      k.pool(-5, 9, 36, 15, 0x48b8ff, 0.9);
      k.halo(-5, 6, 4.6, 32, 14, 0x48b8ff, 0.3);
      k.line(-18, -9, h, -4.6, 0);
      k.line(-18, -9, h, -8, 3);
      k.line(-1.6, 7.6, h, -4.6, 5);
      k.hut(-5, h, -8);
      k.fan(16, side, -6);
      k.hut(12, side, -6);
      k.aerial(17, side, -1);
      // The baskets, the bench, and those who wait for the drum to stop.
      for (const [dx, c] of [[-14, 0xf2ead8], [-1.6, 0xe07aa0]]) { k.box(2.2, 1, 1.5, 0x9fb4c8, dx, 0.9, 7.6); k.box(1.9, 0.7, 1.2, c, dx, 1.7, 7.6); for (const e of [-0.8, 0.8]) k.box(0.2, 0.9, 0.2, 0x2b2730, dx + e, 0, 7.6); }
      k.box(6.4, 0.4, 1.4, 0xa8683c, -8, 1.3, 7);
      k.person(3, -9.4, 7.1, { dy: 1, pose: 'sit' });
      k.person(1, -6.8, 7.1, { dy: 1, pose: 'sit' });
      k.person(4, -0.2, 8.6, { turn: -1.5 });
      k.box(2.2, 4, 1.7, 0xd8322a, 5.4, 0, 6);
      k.box(1.6, 1.8, 0.1, 0xfff0d8, 5.4, 1.9, 6.9, true);
      k.cans(11, 5);
    },
    club() {
      const h = k.house('cinema', 30, 16, 0, 3, { tint: 0xd8b8e8, h: 15.4, cut: [0, 0, 1, 9.25 / 12.4], crown: 0 });
      k.wall(15.7, 20.6, 2.4, 0, 0, 3.6, { front: 'cinema', side: 'm_concrete', top: 'm_concrete', cut: [0.238, 0, 0.762, 1], tint: 0xe8c8f0 });
      k.box(29, 1.6, 5.4, 0x3a1040, 0, 5.4, 5.6);
      k.box(28, 0.2, 5, 0xffb060, 0, 5.2, 5.6, true);
      k.roofNeon('n_club', 25, 0, h + 2, 5.2, 0xff3fa4);
      for (const [dy, s] of [[5.6, 0], [6.8, 1]]) k.bulbs([-14.4, dy, 8.5], [14.4, dy, 8.5], 28, 0xffb0e0, 0.8, 1, s);
      k.box(5, 0.2, 11, 0xb3121f, 0, 0.1, 10);
      k.pool(0, 9, 40, 16, 0xff3fa4, 0.8);
      k.car(7, -12, 13, Math.PI / 2);
      [[-5, 9, 0], [-7, 9.6, 3], [4.6, 9, 4]].forEach(([dx, dz, n]) => k.person(n, dx, dz, { turn: n }));
    },
    boss() {
      k.stone(37, 3, 28, 0, 0, -4, 0xb0a4a0);
      const h = k.house('boss', 26, 16, 0, 2.6, { dy: 3, wet: 0 });
      for (let i = 0; i < 4; i++) k.stone(7.4, 3 - i * 0.75, 1.5, 0, 0, 10.7 + i * 1.5, 0xe8dccc);
      for (const dx of [-14.6, 14.6]) k.prop('tree1', dx, 5, dx, 0.75, null, 3);
      k.box(27, 0.8, 1.2, 0xf0b63a, 0, 9.6, 3);
      k.awning('aw_red', 7, 0, 9.4, 2.6, 6, 0.8);
      k.box(4, 0.14, 8, 0xb3121f, 0, 3.05, 6.6);
      k.pool(0, 7, 28, 12, 0xffb060, 0.8, 3.2);
      k.halo(0, 8, 3.4, 34, 18, 0xff8a4a, 0.3);
      for (const dx of [-4.6, 4.6]) { k.post(0.3, 0.22, 4.4, 0x2b2730, dx, 3, 9); k.ball(0.8, 0xfff0d0, dx, 8, 9, true); k.spark(dx, 8, 9.8, 2.4, 0xffd9a0); }
      for (const dx of [-17.6, 17.6]) k.stone(1.2, 5.2, 28, dx, 0, -4, 0x9a8e90);
      k.person(4, -2.6, 9, { dy: 3 });
      k.person(4, 2.6, 9, { dy: 3 });
      k.car(7, -12, 14, Math.PI / 2);
      k.car(7, 12, 14, Math.PI / 2);
      k.aerial(8, h, -6);
      k.hut(-6, h - 1, -7);
    },
    // The first door the player ever knocked on.
    store() {
      const h = k.house('pops', 25, 15, -6, 4, { wet: 0.42 });
      const side = k.house('brown3', 10.6, 14, 13, 3, { wet: 0.2 });
      k.sign('s_pops', 18, -6, 6.6, 4.6);
      k.awning('aw_red', 24.4, -6, 6.5, 4, 4.2, 1.8);
      k.roofNeon('n_pops', 14.5, -6, h, 1.2, 0xff4a30);
      k.neon('n_cola', 3.6, 5.6, h + 0.5, 2);
      k.pool(-6, 9, 32, 14, 0xffa050, 0.85);
      k.pool(-6, 11, 26, 9, 0xff3a24, 0.4);
      k.fruit(-14, 6.4, 7, 2);
      k.box(4, 2, 1.8, 0xd8322a, -8.4, 0, 6.6);
      k.box(3.5, 0.5, 1.5, 0xf2ead8, -8.4, 2, 6.6);
      for (const [dx, c] of [[-3.4, 0xe23b26], [-2, 0xf5c81f]]) { k.post(0.25, 0.25, 1.4, 0x2b2730, dx, 0, 6.4); k.box(0.9, 0.9, 0.9, 0xc8392a, dx, 1.2, 6.4); k.ball(0.62, c, dx, 2.6, 6.4); }
      k.box(5.4, 0.4, 1.4, 0xa8683c, 2.6, 1.3, 6.4);
      k.person(2, 1.6, 6.5, { dy: 1, pose: 'sit' });
      k.person(0, 4, 6.5, { dy: 1, pose: 'sit' });
      k.boombox(6.2, 0, 6.8, 0.7);
      k.phone(8.4, 7.6);
      k.hut(2, h, -6);
      k.fan(-15.6, h, -5);
      k.line(8.6, 17.4, side, -4, 2);
      k.tank(-10, h, -7.4, 0.85);
      k.prop('firehydrant', 14, 10, 0);
      k.cans(17, 5);
    },
    // Stone, blue light, and too many cars.
    precinct() {
      const h = k.house('precinct', 35, 16, 0, 1.6, { wet: 0.3 });
      // Its little tower, a clock that is always four minutes slow.
      k.stone(9, 1.4, 6, 0, h, -2.6, 0xc4c2d2);
      k.stone(6.4, 5, 4.6, 0, h + 1.4, -2.6, 0xd8d6e6);
      k.stone(7.6, 0.7, 5.6, 0, h + 6.4, -2.6, 0xb4b2c6);
      k.post(3.6, 0.2, 2.6, 0x3f6a70, 0, h + 7.1, -2.6, false, 4);
      k.post(0.16, 0.1, 3, 0xe8b330, 0, h + 9.4, -2.6);
      kit.add(new THREE.CylinderGeometry(1.75, 1.75, 0.2, 18).rotateX(Math.PI / 2), 0xfff2cc, x, y + h + 3.9, z - 0.22, true);
      k.box(0.25, 1.3, 0.1, 0x1c1822, 0, h + 3.9, -0.06);
      k.box(1, 0.25, 0.1, 0x1c1822, 0.4, h + 3.8, -0.06);
      k.spark(0, h + 3.9, 0.4, 3, 0xffe2b0);
      k.stone(12, 1.2, 4.4, 0, 0, 3.8, 0xcfd0de);
      k.stone(13.6, 0.6, 5.6, 0, 0, 4.2, 0xb9bace);
      k.sign('s_police', 24, 0, 10.2, 2.7);
      for (const dx of [-6.6, 6.6]) {
        k.post(0.5, 0.34, 4.6, 0x2b2f3a, dx, 0, 6.6);
        k.ball(1.25, 0x5a9aff, dx, 5.7, 6.6, true);
        k.spark(dx, 5.7, 7.9, 4, 0x3f7dff);
        k.pool(dx, 7.6, 15, 12, 0x3f7dff, 0.8);
      }
      k.halo(0, 10, 2.8, 44, 24, 0x3a6aff, 0.34);
      k.pool(0, 9, 42, 14, 0x3a6aff, 0.5);
      // The mast, the dish, the flag that nobody salutes.
      k.post(0.35, 0.18, 10, 0xc9cedb, 12, h, -6);
      for (const u of [4, 6.4, 8.6]) k.box(2.6, 0.2, 0.2, 0xc9cedb, 12, h + u, -6);
      k.spark(12, h + 10.4, -6, 1.6, 0xff3020);
      k.post(0.2, 0.2, 8, 0xd5d9de, -13, h, -0.6);
      k.box(4.6, 2.7, 0.16, 0x2f5fc0, -10.6, h + 5, -0.6);
      k.box(4.6, 0.7, 0.2, 0xe8ecf6, -10.6, h + 6, -0.6);
      k.hut(7.4, h, -8);
      k.fan(-6, h, -8, 1.2);
      k.fan(-9.6, h, -8, 1.2);
      for (const [dx, dz, t] of [[-14.4, 8.6, 0.35], [-9.6, 9.4, 0.35], [14, 8.8, -0.4]]) {
        k.shown('police', dx, 0, dz, t, 1.1, 1.1, 0xc8d8ff);
        k.spark(dx - 0.6, 3.4, dz + 0.4, 2, 0xff2a20, 1, dx);
        k.spark(dx + 0.6, 3.4, dz + 0.4, 2, 0x3a6aff, 1, dx + 0.5);
      }
      for (const dx of [-3.4, 3.4]) { k.box(4.4, 0.7, 0.3, 0x3f6fd0, dx, 1.4, 11); for (const e of [-1.6, 1.6]) k.box(0.3, 1.6, 1.2, 0xe8ecf6, dx + e, 0, 11); }
      k.person(3, 3.2, 7.6, { turn: 0.2 });
    },
  };
  (make[kind] ?? make.bar)();
}
