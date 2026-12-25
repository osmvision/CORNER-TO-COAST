// The nine corners of the player's own streets, each a small scene of its own.
import * as THREE from 'three';
import { PAINTS, lot } from '/js/dress.js';
import { docks, garage, pawn } from '/js/places.js';

/** What stands on a corner, at the back of its block: the front is left to whoever holds it. */
export function cornerBuilding(kit, id, x, z) {
  const k = lot(kit, x, 1.6, z);
  const make = {
    // Four brownstones and their steps, where the dice roll.
    stoop() {
      const houses = [['brown3', -3.07, 0xb9a48c], ['brown1', 0, 0x9a7f74], ['brown2', 3.07, 0xa89a98], ['brown4', -3.07, 0x94767c]];
      const tops = houses.map(([name, door, base], i) => {
        const dx = -14.1 + i * 9.4;
        k.stone(9.4, 2.8, 14.4, dx, 0, -5, base);
        const top = k.house(name, 9.4, 14, dx, 2, { dy: 2.8, wet: 0, crown: 1.3 });
        for (let s = 0; s < 5; s++) k.box(3.4, 2.8 - s * 0.56, 1.15, [0xf2d2ac, 0xd9b48c][s % 2], dx + door, 0, 2.7 + s * 1.15);
        for (const e of [-2, 2]) {
          k.box(0.6, 3.7, 1.6, 0x8f6a58, dx + door + e, 0, 2.9);
          k.box(0.6, 2.4, 2, 0x8f6a58, dx + door + e, 0, 4.7);
          k.box(0.9, 2.6, 0.9, 0xa87e68, dx + door + e, 0, 7.4);
          k.ball(0.45, 0xffd9a0, dx + door + e, 3, 7.4, true);
        }
        k.pool(dx + door, 8, 9, 11, 0xff9a40, 0.6);
        k.halo(dx + door, 5.4, 8, 7, 8, 0xffa04a, 0.42);
        return top;
      });
      k.tank(-15.5, tops[0], -8, 0.95);
      k.line(-8.4, -1.2, tops[1], -3, 1);
      k.line(-8.4, -1.2, tops[1], -7.5, 4);
      k.coop(14.6, tops[3], -6);
      k.aerial(10.8, tops[3], -2);
      k.aerial(2.4, tops[2] - 0.6, -3, -0.3);
      // The game on the pavement, and those who watch it from the steps.
      k.box(3.6, 0.12, 2.6, 0xc49a62, -4.7, 0.1, 10.6);
      for (const [a, b] of [[-0.5, 0], [0.4, 0.4]]) k.box(0.5, 0.5, 0.5, 0xfff6e0, -4.7 + a, 0.2, 10.6 + b, true);
      [[-7.2, 10.2, 1.6], [-2.2, 10.8, -1.6], [-5.6, 12.7, 2.9], [-3.6, 8.5, 0.2]].forEach(([dx, dz, turn], i) => k.person(i, dx, dz, { turn, pose: i % 2 ? 'sit' : 'stand' }));
      k.person(4, 7.2, 5, { dy: 1.7, pose: 'sit' });
      k.person(5, 11.4, 6.2, { dy: 1.1, pose: 'sit' });
      k.person(2, -17.2, 5, { dy: 1.7, pose: 'sit' });
      k.boombox(8.7, 1.7, 5.2, 0.8);
      k.pool(-4.7, 10.6, 13, 9, 0xffb860, 0.6);
      k.cans(1.2, 4);
      k.cans(16.4, 4);
      k.prop('tree1', -17.5, 11, 1, 0.72);
      k.prop('tree2', 17.4, 10.5, 2, 0.66);
      // Bulbs left up since the block party.
      k.garland([-18.4, 11.4, 2.6], [-6, 9.4, 9.8], 9);
      k.garland([-6, 9.4, 9.8], [6.4, 11.6, 2.6], 9);
      k.garland([6.4, 11.6, 2.6], [17.4, 7.2, 10.5], 9);
      k.post(0.2, 0.16, 9.6, 0x2b2730, -6, 0, 9.8, false, 6);
      k.hydrant(14.6, 11.2, -1);
      k.person(1, 5.2, 11.6, { turn: 1.4 });
      k.person(3, 7.4, 9.6, { turn: 0.9 });
    },
    // Fruit up to the knees, and a name in lights over it that never goes off.
    kim() {
      const h = k.house('grocery', 27, 15, -5, 4);
      const side = k.house('brown1', 10.4, 14, 14, 3, { wet: 0.2 });
      k.awning('aw_green', 26.6, -5, 6.9, 4, 4.4, 1.9);
      k.garland([-18, 5.1, 8.3], [8, 5.1, 8.3], 11, 0.5, 0xffe0a0);
      k.fruit(-12.2, 6.4, 11, 3);
      k.fruit(4, 6.4, 6.4, 3);
      k.roofNeon('n_kims', 18, -5, h, 1.4, 0xa8d84a);
      k.neon('n_open', 3.6, 9.9, 6, 5.4);
      k.box(3.8, 10.8, 0.5, 0x17131c, 9.9, 5.9, 4.9);
      k.halo(9.9, 11, 4.6, 11, 17, 0x35e07a, 0.35);
      k.pool(-5, 9.6, 34, 13, 0xffc060, 0.75);
      k.pool(4, 12, 24, 9, 0x35e07a, 0.35);
      k.person(3, -3.4, 6.6, { turn: 0.4 });
      k.person(1, -4.6, 9.6, { turn: 2.6 });
      // Flowers, ice, empties.
      [0xf05a8a, 0xffd23a, 0xf2ead8, 0xe0392a].forEach((c, i) => { k.post(0.6, 0.75, 1.3, 0x7f93a8, 11.4 + i * 1.7, 0, 6.4); k.ball(0.85, c, 11.4 + i * 1.7, 1.8, 6.4); });
      k.box(3, 3.4, 2, 0xdfeaf2, 16.6, 0, 9);
      k.box(2.5, 1, 0.12, 0x2f8fe0, 16.6, 2.1, 10.05, true);
      k.hut(4.4, h, -6);
      k.fan(-15, h, -4);
      k.fan(-11, h, -5.4, 0.8);
      k.tank(14.6, side, -6, 0.9);
      k.aerial(11, side, -1);
    },
    // The bus at its shelter, the pay phone, and the big board over the roofs.
    shelter() {
      const h = k.house('f_low', 24, 14, -7, 0, { wet: 0 });
      const side = k.house('f_tan', 12, 13, 12.6, 0, { wet: 0 });
      k.wall(21, 9.9, 0.8, -7, h + 2, -1, { front: 's_board', side: 'm_white', top: 'm_white', roof: 0.5 });
      for (const dx of [-15, -9.6, -4.4, 1]) { k.box(0.4, 11, 0.4, 0x2b2730, dx, h, -2); k.beam([dx, h + 9, -2], [dx, h, -6.5], 0.2, 0x2b2730); }
      k.box(22, 0.3, 1.8, 0x3a3540, -7, h + 1.6, 0.2);
      for (const dx of [-15, -11, -7, -3, 1]) { k.box(0.9, 0.5, 0.9, 0xfff0c0, dx, h + 1.9, 0.8, true); k.halo(dx, h + 4.4, -0.4, 6, 8, 0xffe2a0, 0.35); }
      k.halo(-7, h + 7, 0, 34, 20, 0x38c8c0, 0.2);
      k.line(8, 17, side, -4, 5);
      k.fan(10, side, -8);
      // The bus.
      const [bx, bz] = [-5.6, 7];
      k.wall(24, 6.2, 5.4, bx, 0.7, bz, { front: 's_bus', side: 's_busfront', top: 'm_white', tint: 0xffffff, roof: 0.5 });
      k.box(23, 0.5, 4.6, 0xb8b0c0, bx, 6.9, bz);
      for (const dx of [-6, 1, 7]) k.box(3, 0.5, 2.2, 0x8f8a9c, bx + dx, 7.4, bz);
      for (const dx of [-7.4, 7.2]) {
        kit.add(new THREE.CylinderGeometry(1.35, 1.35, 5.7, 14).rotateX(Math.PI / 2), 0x17141c, x + bx + dx, 1.6 + 1.35, z + bz);
        kit.add(new THREE.CylinderGeometry(0.6, 0.6, 5.8, 10).rotateX(Math.PI / 2), 0xa8a4b0, x + bx + dx, 1.6 + 1.35, z + bz);
      }
      k.mirror('s_bus', 24, bx, bz + 2.8, 7, 0.26);
      k.pool(bx, bz + 5, 28, 9, 0xc8ffe0, 0.42);
      k.pool(bx + 18, bz, 15, 7, 0xfff0c0, 0.8);
      for (const e of [-1.9, 1.9]) k.spark(bx + 12.2, 2.2, bz + e, 1.4, 0xfff0c8);
      // The shelter: glass, a bench, a lit bill at its end.
      for (const dx of [10, 18.4]) for (const dz of [4.4, 7.6]) k.box(0.3, 5.6, 0.3, 0x3a3f4a, dx, 0, dz);
      k.box(9.6, 0.5, 4.6, 0x4a5060, 14.2, 5.6, 6);
      k.box(9, 0.3, 0.3, 0xe8f6ff, 14.2, 5.2, 7.6, true);
      k.box(6, 0.4, 1.4, 0xa8683c, 13.4, 1.4, 5.4);
      k.wall(0.4, 4.6, 3, 18.4, 0.6, 6, { front: 'm_bills', side: 'm_bills' });
      k.pool(14, 7.6, 14, 9, 0xbfe6ff, 0.55);
      k.person(0, 12.4, 5.9, { dy: 1.1, pose: 'sit' });
      k.person(3, 15.8, 7.4, { turn: -1.2 });
      k.phone(17.4, 11.4);
    },
    goldstar() { pawn(k); k.car(4, 10, 9.4, Math.PI / 2); },
    // The picture palace: a deep roof of light, and a name one letter wide that is seen from anywhere.
    rialto() {
      const [bw, full] = [30, (30 * 12.4) / 18];
      const wing = (full * 9.25) / 12.4;
      const h = k.house('cinema', bw, 16, 1, 2.6, { h: wing, cut: [0, 0, 1, 9.25 / 12.4], crown: 0, wet: 0 });
      k.wall(15.7, full, 2.4, 1, 0, 3.2, { front: 'cinema', side: 'm_concrete', top: 'm_concrete', cut: [0.238, 0, 0.762, 1], tint: 0xffffff });
      k.mirror('cinema', bw, 1, 8.6, 8, 0.3);
      // The marquee.
      const [mw, mh, md] = [25, 5.2, 7];
      k.wall(mw, mh, md, 1.6, 5.4, 6.2, { front: 's_marquee', side: 's_marqside', top: 'm_white', roof: 0.22 });
      k.box(mw - 1, 0.2, md - 0.8, 0xffc060, 1.6, 5.2, 6.2, true);
      const [l, r, f] = [1.6 - mw / 2, 1.6 + mw / 2, 9.8];
      for (const dy of [5.5, 10.5]) {
        k.bulbs([l, dy, f], [r, dy, f], 26, 0xffd98a, 0.8, 1, dy > 8 ? 1 : 0);
        k.bulbs([l, dy, 2.8], [l, dy, f], 7, 0xffd98a, 0.8, 1);
        k.bulbs([r, dy, f], [r, dy, 2.8], 7, 0xffd98a, 0.8, 1);
      }
      k.halo(1.6, 8, 5.8, 40, 20, 0xffb050, 0.4);
      k.pool(1.6, 11, 40, 17, 0xffb050, 0.95);
      // The blade.
      const [bh, by] = [20.6, 5.2];
      k.wall(4.4, bh, 1.4, -13.6, by, 5.4, { front: 's_blade', side: 'm_white', top: 'm_white', tint: 0xffffff, roof: 0.4 });
      k.bulbs([-16, by, 6.2], [-16, by + bh, 6.2], 18, 0xffe2a0, 0.8);
      k.bulbs([-11.2, by, 6.2], [-11.2, by + bh, 6.2], 18, 0xffe2a0, 0.8);
      k.bulbs([-15.2, by + bh + 0.3, 6.2], [-12, by + bh + 0.3, 6.2], 4, 0xffe2a0, 0.8);
      k.halo(-13.6, by + bh / 2, 5, 15, 30, 0xff3a2a, 0.42);
      k.pool(-13, 10, 16, 12, 0xff3a2a, 0.5);
      // The carpet, its rope, and those who wait.
      k.box(6, 0.16, 7, 0xb3121f, 1.6, 0.1, 10.4);
      for (const e of [-3.6, 3.6]) for (const dz of [9.4, 11.5, 13.6]) { k.post(0.22, 0.16, 1.7, 0xf0b63a, 1.6 + e, 0, dz); k.ball(0.3, 0xffd77a, 1.6 + e, 1.8, dz); }
      [[-4.6, 11, 0], [-6.4, 10.6, 1], [-8.2, 11.3, 4], [7.4, 11, 3], [9, 10.4, 5], [1.2, 12, 2]].forEach(([dx, dz, n]) => k.person(n, dx, dz, { turn: Math.PI + n }));
      k.hut(9, h, -8);
      k.fan(-6, h, -8);
      k.fan(-2.4, h, -8.6, 0.8);
      k.aerial(13, h, -4);
    },
    cabstand() { garage(k, true); },
    dock9() { docks(k); },
    // The pole that never stops, and the corner where the music is.
    barber() {
      const h = k.house('barber', 16, 14, -11, 3);
      k.sign('s_barber', 13.4, -11, 6.1, 3.6);
      k.roofNeon('n_shorty', 16, -11, h, 1.4, 0xff5a4a);
      const [px, pz] = [-1.6, 5.4];
      k.post(1.7, 1.7, 0.9, 0xe8b330, px, 0, pz, false, 14);
      k.kit.walls.shine.pole(1.35, 8.6, x + px, 1.6 + 0.9, z + pz);
      k.post(1.7, 1.7, 0.8, 0xe8b330, px, 9.5, pz, false, 14);
      k.ball(1.5, 0xfff4dc, px, 11.4, pz, true);
      k.spark(px, 11.4, pz + 1, 3.2, 0xffe6c0);
      k.halo(px, 6, pz + 0.4, 12, 18, 0xffb0a0, 0.35);
      k.pool(px, pz + 2.4, 13, 10, 0xffd0b0, 0.6);
      // The painted wall, and the yard in front of it.
      k.wall(19, 20, 12, 10.4, 0, -8.4, { front: 'g_mural', side: 'side', top: 'roof1', tint: 0xffffff });
      k.stone(19.6, 0.9, 12.6, 10.4, 20, -8.4, 0xb5a39c);
      for (const dx of [4, 10.4, 16.8]) { k.beam([dx, 20.6, -2.6], [dx, 20.2, -0.4], 0.16, 0x2b2730); k.box(1.2, 0.4, 0.8, 0xfff0c0, dx, 19.8, -0.2, true); k.halo(dx, 16, -2.2, 10, 13, 0xffd9a0, 0.26); }
      k.tank(14.6, 20.9, -9, 0.95);
      k.aerial(6, 20.9, -6);
      k.pool(10.4, 5, 26, 18, 0xffb060, 0.9);
      k.box(7.4, 0.14, 5.6, 0xc99a5e, 9.6, 0.1, 5.8, false, 0.12);
      k.person(0, 9.8, 5.8, { pose: 'spin', turn: 0.5 });
      [[4.6, 4.4, 1, 1.2], [4.9, 7.4, 3, 1.8], [14.8, 4.6, 5, -1.2], [15.2, 7.4, 2, -1.9], [8.2, 1.4, 4, 0.1], [11.6, 1.2, 1, -0.2]].forEach(([dx, dz, n, turn]) => k.person(n, dx, dz, { turn }));
      k.boombox(13.4, 0, 1.4, 1.35);
      k.boombox(5.8, 0, 1.4, 1.1);
      k.tyres(17.6, 1.4, 4);
    },
    // The train goes over; under it, those who have nowhere else to go.
    overpass() {
      const [deck, back] = [13, -9];
      k.wall(38, 7, 1.2, 0, 0, back - 5, { front: 'g_wall', side: 'm_concrete', top: 'm_concrete', tint: 0xffffff, cut: [0, 0.02, 1, 0.98] });
      for (const dx of [-17, -5.7, 5.7, 17]) {
        for (const dz of [back - 3, back + 4.6]) {
          k.box(1.3, deck - 1, 1.3, 0x3f5a58, dx, 0, dz);
          k.box(2.3, 0.8, 2.3, 0x35504e, dx, 0, dz);
          for (const e of [-1, 1]) k.beam([dx, deck - 4.6, dz], [dx + e * 3.6, deck - 0.6, dz], 0.4, 0x3f5a58);
        }
      }
      // The deck, on iron girders.
      k.box(54, 1.9, 1, 0x4a6a66, 0, deck - 1.4, back + 5);
      for (let i = -13; i <= 13; i++) k.box(0.35, 1.9, 1.3, 0x35504e, i * 2.05, deck - 1.4, back + 5);
      k.box(54, 0.6, 11, 0x3a3238, 0, deck, back);
      for (const dz of [back - 1.6, back + 1.6]) k.box(54, 0.35, 0.3, 0xb9b4c4, 0, deck + 0.6, dz);
      for (const dz of [back - 5.2, back + 5.2]) {
        k.box(54, 0.22, 0.22, 0x6f8f88, 0, deck + 2.2, dz);
        for (let i = -9; i <= 9; i++) k.box(0.22, 1.7, 0.22, 0x6f8f88, i * 2.95, deck + 0.5, dz);
      }
      [['s_train', -13.4], ['s_train2', 13.4]].forEach(([name, dx]) => {
        k.wall(26, 5.7, 5, dx, deck + 1.2, back, { front: name, side: 'm_white', top: 'm_white', tint: 0xffffff, roof: 0.34 });
        k.box(25, 0.5, 3.4, 0x77788c, dx, deck + 6.9, back);
        for (const e of [-8, 0, 8]) k.box(3.4, 0.5, 2, 0x5a5b6c, dx + e, deck + 7.4, back);
        k.halo(dx, deck + 5.6, back + 2.7, 32, 9, 0xffc870, 0.28);
      });
      // Under it.
      k.fire(0, 3.4);
      k.pool(0, back - 1, 40, 14, 0xff8a3a, 0.5);
      k.halo(0, 5, back - 4.2, 44, 14, 0xff8a3a, 0.34);
      const tent = (dx, dz, c, turn) => {
        kit.add(new THREE.CylinderGeometry(2.9, 2.9, 6.4, 3, 1).rotateX(-Math.PI / 2).scale(1, 0.92, 1).rotateY(turn), c, x + dx, 1.6 + 1.35, z + dz);
        const [s, o] = [Math.sin(turn), Math.cos(turn)];
        kit.add(new THREE.CylinderGeometry(1.9, 1.9, 0.12, 3, 1).rotateX(-Math.PI / 2).rotateY(turn), 0xffa550, x + dx + s * 3.24, 1.6 + 1.05, z + dz + o * 3.24, true);
        k.pool(dx + s * 5, dz + o * 5, 7, 6, 0xffa550, 0.5);
      };
      tent(-12.4, 3.2, 0x3f8a7c, 0.5);
      tent(12.6, 2.6, 0xd8622f, -0.55);
      tent(-6.6, -4.4, 0x4a6fae, 0.15);
      // A roof of tin sheets and doors.
      k.box(7, 4, 4.6, 0x7a5a48, 8.4, 0, -6);
      k.box(8, 0.35, 6, 0x9a9fb0, 8.4, 4.1, -5.6, false, 0.05);
      k.box(1.7, 2.9, 0.12, 0xffb060, 7.4, 0, -3.65, true);
      k.box(5, 1.3, 2, 0x8a3f3a, -2.8, 0, 8, false, 0.35);
      k.box(5, 1.5, 0.7, 0x8a3f3a, -3.1, 1.1, 8.8, false, 0.35);
      [[-2.6, 3, 1.6, 0], [2.4, 4.4, -1.9, 3], [1, 0.8, 0.2, 5], [3.2, 1.8, -1.2, 2]].forEach(([dx, dz, turn, n]) => k.person(n, dx, dz, { turn }));
      k.prop('dumpster', 17, 8.4, 0.4);
      k.tyres(-17.4, 8, 3);
      k.lamp(-18.4, 1.4, 9.6, 1);
      k.lamp(18.6, 1.4, 9.6, -1);
    },
  };
  make[id]?.();
}
