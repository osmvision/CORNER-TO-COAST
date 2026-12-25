// The nine corners of the player's own streets, each a small scene of its own.
import * as THREE from 'three';
import { PAINTS, building } from '/js/places.js';

/** What stands on a corner, at the back of its block: the front is left to its name. */
export function cornerBuilding(kit, id, x, z) {
  if (id !== 'overpass') z += 3;
  const y = 1.6;
  const w = kit.walls;
  const box = (bw, h, d, c, dx, dy, dz, lit) => kit.box(bw, h, d, c, x + dx, y + dy, z + dz, lit);
  const post = (r1, r2, h, c, dx, dy, dz, lit, n) => kit.post(r1, r2, h, c, x + dx, y + dy, z + dz, lit, n);
  const house = (name, bw, d, dx, dz, more) => w.house(name, bw, d, x + dx, y, z + dz, more);
  const sign = (name, bw, dx, dy, dz) => w.sign(name, bw, x + dx, y + dy, z + dz);
  const prop = (name, dx, dz, turn, scale, tint) => kit.prop(name, x + dx, y, z + dz, turn, scale, tint);
  const stone = (bw, h, d, dx, dy, dz, tint) => w.box(bw, h, d, x + dx, y + dy, z + dz, { front: 'm_concrete', top: 'm_concrete', tint });
  const make = {
    // Three brownstones and the steps where the dice roll.
    stoop() {
      [['brown1', -12, 0], ['brown2', 0, 3.9], ['brown3', 12, -3.9]].forEach(([name, dx, door]) => {
        stone(11.8, 2.2, 15.6, dx, 0, -6, 0xb9a48c);
        w.house(name, 11.8, 15, x + dx, y + 2.2, z - 6);
        for (let i = 0; i < 4; i++) stone(4.6, 2.2 - i * 0.55, 1.3, dx + door, 0, 2.3 + i * 1.3, 0xfff0d8);
        for (const s of [-2.5, 2.5]) for (const [h, dz] of [[3.6, 2.4], [2.9, 4.2], [2.2, 6]]) { box(0.35, h, 0.35, 0x4a3f38, dx + door + s, 0, dz); box(0.35, 0.3, 2, 0x4a3f38, dx + door + s, h - 0.3, dz + 0.7); }
      });
      prop('tree1', -17, 9, 1, 0.8);
      prop('firehydrant', 7, 10, 0);
    },
    kim() {
      const h = house('grocery', 32, 16, 0, -6);
      sign('s_kim', 24, 0, h * 0.45, 2.6);
      w.awning('aw_green', 30, 5, 2, x, y + h * 0.44, z + 2);
      [0xc9402f, 0xe0a52e, 0x7a9f3f, 0xd9782a, 0x8a4a7a, 0xc9402f, 0x7a9f3f].forEach((c, i) => {
        if (i === 4) return;
        box(3, 1.5, 2.4, 0x9a774a, -13 + i * 4.3, 0, 8);
        box(2.6, 0.7, 2, c, -13 + i * 4.3, 1.5, 8);
      });
      prop('watertower', -8, -9, 0.4, 0.9);
    },
    // A bus at its shelter, the pay phone, and the big board over the roofs.
    shelter() {
      const h = house('f_low', 26, 13, -5, -9);
      for (const dx of [-9, -1]) box(0.5, 2, 0.5, 0x3a3631, dx, h, -4);
      sign('s_board', 15, -5, h + 1, -3.4);
      house('f_tan', 11, 13, 14, -9);
      w.box(26, 7.4, 6.4, x - 6, y + 0.6, z + 6, { front: 's_bus', side: 's_busfront', top: 'm_white', tint: 0xffffff, roof: 0.86 });
      for (const dx of [10, 18]) post(0.25, 0.25, 6.4, 0x3a3f45, dx, 0, 8);
      box(9.4, 0.5, 4.4, 0x3a3f45, 14, 6.4, 7.4);
      box(7, 0.8, 1.6, 0x8a5a36, 14, 1.4, 6);
      box(2, 5.6, 2, 0x2a6f9c, 17.6, 0, 12);
      box(2.1, 1, 2.1, 0xffcf7a, 17.6, 5.6, 12, true);
    },
    goldstar() {
      building(kit, 'pawn', x, z, y);
      prop('sedan', 8, 12, Math.PI / 2, 1, PAINTS[4]);
    },
    // The marquee, its bulbs, and the sign one letter wide.
    rialto() {
      const h = house('cinema', 34, 17, 0, -7);
      w.box(26, 5.7, 6, x + 2, y + 6.4, z + 4.4, { front: 's_marquee', side: 's_marqside', top: 'm_white', roof: 0.55 });
      for (let i = 0; i < 12; i++) box(0.7, 0.4, 0.7, 0xffe9a8, -9.6 + i * 2.1, 6, 6.6, true);
      w.box(5, 21, 1.6, x - 13.4, y + 8, z + 3, { front: 's_blade', side: 'm_white', top: 'm_white', roof: 0.5 });
      box(9, 0.25, 9, 0x9c1f2e, 2, 0, 7);
      prop('watertower', 9, -10, 0.4, 0.8);
      return h;
    },
    cabstand() {
      const h = house('garage', 34, 15, 0, -8);
      sign('s_cab', 22, -5.5, h, -1);
      [[-13, 0.12], [-6.4, 0.12], [0.4, 0.12], [7.4, 0.12]].forEach(([dx, t]) => prop('taxi', dx, 7, t));
      prop('taxi', 14, 9, -0.5);
    },
    dock9() {
      building(kit, 'docks', x, z, y);
    },
    barber() {
      const h = house('barber', 16, 16, -10, -6);
      sign('s_barber', 13, -10, h * 0.45, 2.6);
      house('f_tene', 15, 16, 6.4, -6);
      for (let i = 0; i < 6; i++) post(0.8, 0.8, 1, [0xd9342a, 0xffffff, 0x2a5fbf][i % 3], -1.4, 1.6 + i, 3.4, true, 10);
      post(1, 0.7, 0.8, 0xe8b330, -1.4, 7.6, 3.4);
      prop('stationwagon', -8, 12, Math.PI / 2);
      prop('tree0', 17, 8, 2, 0.8);
    },
    // The interchange on its columns, cars on it, the fire and the tents below.
    overpass() {
      for (const dx of [-15, 0, 15]) for (const dz of [-11, -1]) stone(2.6, 11, 2.6, dx, 0, dz, 0xb8ac9c);
      stone(54, 2, 15, 0, 11, -6, 0xc8bcaa);
      for (const dz of [-13.2, 1.2]) stone(54, 1.8, 0.7, 0, 13, dz, 0xe6dac8);
      for (let i = 0; i < 8; i++) box(3.4, 0.1, 0.5, 0xe8b330, -23 + i * 6.6, 13, -6);
      kit.prop('sedan', x - 9, y + 13, z - 9.6, Math.PI / 2, 1, PAINTS[0]);
      kit.prop('stationwagon', x + 10, y + 13, z - 2.6, -Math.PI / 2);
      kit.prop('sedan', x + 18, y + 13, z - 9.6, Math.PI / 2, 1, PAINTS[2]);
      for (const [dx, c] of [[-12, 0x5f7a5a], [11, 0xa8763f]]) kit.add(new THREE.ConeGeometry(4.6, 5.4, 4).rotateY(Math.PI / 4), c, x + dx, y + 2.7, z + 8);
      post(1.1, 1.1, 2, 0x4a3b32, 0, 0, 8);
      post(1, 0.2, 2.6, 0xff8a2a, 0, 2, 8, true, 6);
      prop('dumpster', 17, 10, 0.4);
    },
  };
  make[id]?.();
}
