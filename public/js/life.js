// What moves in a city: the lamps and their light on the wet streets, the traffic, the law, the train,
// and the people on the pavements. The parts are in air.js, traffic.js, folk.js, windows.js and train.js.
import * as THREE from 'three';
import { BEAT_BLUE, BEAT_RED, CONE, Glows, HALO, POOL, SHAFT, WET, buzz, makeAir, makeGrade, makeSteam, wetGround } from '/js/air.js';
import { DANCE, STAND, TALK, WALK, makeDogs, makePeople, makePigeons } from '/js/folk.js';
import { carGeometry, carPaint, isGreen, makeTraffic } from '/js/traffic.js';
import { makeTrain } from '/js/train.js';
import { frontsOf, makeWindows } from '/js/windows.js';

const RED = 0xff2a1c;
const LAMP = 0xffa646;
/** The paint of 1980: cream, powder blue, burgundy, mustard, silver, orange, bottle green, white. */
const PAINTS = [0xcdb98c, 0x6f9fc4, 0xa8324a, 0xd6982c, 0x9aa1b0, 0xd9622c, 0x3f8a62, 0xd8d2c4, 0x4a62ad, 0xb8433a, 0x7d5aa0];

/** Where people stand and talk at home, from the middle of each block; the rest of the pavement belongs to somebody else. */
const SPOTS = {
  stoop: [[-7, 15.4], [12, 15]], kim: [[-9, 15.4], [9, 15.6]], shelter: [[5, 15.4], [-7, 15.6]],
  goldstar: [[-9, 15]], rialto: [[-9, 15], [12, 15]], cabstand: [[-4, 16], [15, 16]],
  dock9: [[2, 16]], barber: [[7, 15]], overpass: [[12, 15.6]],
};

/**
 * `blocks`: [{i, j, c: the middle, named, site}]. The city is a square of `grid` blocks, `pitch` apart,
 * from -`half` to `half`.
 */
export function makeLife({ scene, keep, kit, rand: seed, home, night, blocks, heat, half, grid, pitch, block, street }) {
  // Its own dice: whatever is added here, the rest of the city stays as it was.
  let dice = Math.floor(seed() * 2147483646) + 1;
  const rand = () => { dice = (dice * 16807) % 2147483647; return dice / 2147483647; };
  const edge = block / 2;
  const line = (s) => -half - street / 2 + s * pitch;
  // At home the eye stays on the middle of the city, so that is where everybody is.
  const [lo, hi] = home ? [2, 7] : [0, grid];
  const near = blocks.filter((b) => !home || (b.i >= 2 && b.i <= 6 && b.j >= 2 && b.j <= 6));
  // The far row lies behind the train, in the mist: nobody would see who walks there.
  const seen = home ? near.filter((b) => b.j > 2) : near;
  const paved = (b) => (b.named ? 1.66 : 1.2);

  const air = makeAir({ scene, keep, floorY: 0.3 });
  const clock = air.uniforms.time;
  const still = new Glows();
  const moving = new Glows();
  const railway = new Glows();
  const stains = new Glows();
  const steps = new Glows();

  // ── The lamps, and what they show ─────────────────────────────────────
  const signals = [];
  for (const b of near) {
    for (const [dx, dz, turn] of [[-edge + 5, edge - 1, Math.PI / 2], [edge - 1, -4, Math.PI]]) {
      if (!home && rand() < 0.35) continue;
      const [x, z] = [b.c.x + dx, b.c.z + dz];
      kit.prop('streetlight', x, paved(b) - 0.2, z, turn);
      if (!night) continue;
      const [hx, hz] = [x - Math.cos(turn) * 2.3, z + Math.sin(turn) * 2.3];
      still.add(POOL, hx, 1.9, hz, 27, 27, LAMP, home ? 0.42 : 0.3);
      still.add(HALO, hx, 11.3, hz, 9, 9, LAMP, 0.8);
      // The air around a lamp glows, and so does the wall behind it.
      still.add(HALO, hx, 9, hz, 38, 30, LAMP, home ? 0.22 : 0.15, { soft: 1 });
      still.add(SHAFT, hx, 11, hz, 13, 10.5, LAMP, 0.16);
      still.add(WET, hx, 11, hz, 6.5, 36, LAMP, 0.8);
    }
    if (rand() < 0.4) kit.prop('firehydrant', b.c.x - edge + 1.4, paved(b) - 0.2, b.c.z + 9, 0);
    if (rand() < 0.6) {
      const [x, z] = [b.c.x + edge - 1.2, b.c.z + edge - 1.2];
      kit.prop('trafficlight', x, paved(b) - 0.2, z, Math.PI);
      if (!night) continue;
      // Red and green lie on top of each other; one of them is out.
      signals.push([b.i + 1, b.j + 1, ...[0xff3020, 0x30ff90].map((color) => [
        moving.add(HALO, x, 8, z + 1, 5, 5, color, 1),
        moving.add(WET, x + 2, 8, z + 2, 5, 26, color, 0.7),
      ])]);
    }
  }
  // Every sign and every shop window is in the wet pavement again, upside down.
  if (night) {
    for (const [x, y, z, w, d, color, , up] of [...kit.walls.lights]) {
      if (!up) { still.add(WET, x, 6, z, w * 0.8, 22, color, 0.4); continue; }
      const flick = rand() < 0.35 ? buzz(rand()) : 0;
      const wide = w / 1.6;
      still.add(HALO, x, y, z + 2, wide * 1.7, Math.max(12, d * 1.1), color, 0.55, { flick, soft: 1 });
      still.add(POOL, x, 1.9, z + 8, wide * 1.6, 20, color, home ? 0.36 : 0.14, { flick });
      still.add(WET, x, y, z + 1, wide * 1.1, 36, color, 1.25, { flick });
    }
  }

  // ── The traffic ───────────────────────────────────────────────────────
  if (night) makeWindows({ air, keep, rand, fronts: frontsOf(kit.walls), most: home ? 90 : 160 });
  const cops = Math.min(6, 1 + Math.floor(heat / 14));
  const cabs = 6;
  const count = home ? 34 : 46;
  const traffic = makeTraffic({ rand, lo, hi, line, count, fast: (n) => (n < cops ? 36 : 24 + rand() * 10) });
  // Others are parked along the kerb, between the crossings.
  const parked = seen.flatMap((b) => [[-12, 0], [-2.5, 0], [7, 0], [-9, 1], [2, 1]].filter(() => rand() < (home ? 0.4 : 0.14)).map(([slot, along]) => (along
    ? { x: b.c.x + edge + 1.7, z: b.c.z + slot, turn: 0 } : { x: b.c.x + slot, z: b.c.z + edge + 1.7, turn: -Math.PI / 2 })));
  const paint = keep(carPaint(night));
  const wagons = 7;
  const fleet = [['police', cops], ['taxi', cabs], ['stationwagon', wagons], ['sedan', count - cops - cabs - wagons + parked.length]].map(([name, n]) => {
    const mesh = keep(new THREE.InstancedMesh(carGeometry(name, night), paint, n));
    mesh.frustumCulled = false;
    scene.add(mesh);
    return mesh;
  });
  const tint = new THREE.Color();
  const dress = (mesh, at) => mesh.setColorAt(at, tint.set(PAINTS[Math.floor(rand() * PAINTS.length)]));
  const cars = traffic.cars.map((car, n) => {
    let [k, at] = [0, n];
    while (at >= fleet[k].count) at -= fleet[k++].count;
    if (k > 1) dress(fleet[k], at);
    const lamps = [];
    // [glow, sideways, up, ahead, does it follow the brake]
    const lamp = (kind, w, l, color, strength, side, up, ahead, more) => lamps.push([moving.add(kind, 0, 0, 0, w, l, color, strength, more), side, up, ahead, !!more?.brake]);
    if (night) {
      lamp(CONE, 15, 34, 0xffe6b0, 0.62, 0, 0.3, 3.2);
      for (const s of [-1, 1]) {
        lamp(HALO, 3.8, 3.8, 0xffeec4, 0.9, s, 1.2, 3.6);
        lamp(HALO, 3.6, 3.6, RED, 0.9, s, 1.4, -3.5, { brake: true });
      }
      lamp(WET, 4, 17, 0xfff0cc, 0.75, 0, 1.5, 3.8);
      lamp(WET, 4.5, 20, RED, 0.8, 0, 1.6, -3.8, { brake: true });
    }
    if (k === 0) {
      const k2 = night ? 1 : 0.45;
      for (const [s, color, flick] of [[-1, 0xff2020, BEAT_RED], [1, 0x2a6bff, BEAT_BLUE]]) {
        lamp(HALO, 9, 9, color, k2, s, 3.1, 0, { flick });
        lamp(HALO, 50, 34, color, 0.6 * k2, s * 3, 5, 0, { flick, soft: 1 });
        lamp(POOL, 40, 40, color, 0.6 * k2, s * 3, 1.9, 0, { flick });
        if (night) lamp(WET, 6, 22, color, 0.8, s, 3, 0, { flick });
      }
    }
    return { car, mesh: fleet[k], at, lamps, shade: stains.add(1, 0, 0, 0, 4.6, 8.8, 0xffffff, 0.75), m: new THREE.Matrix4() };
  });
  parked.forEach(({ x, z, turn }, n) => {
    const at = fleet[3].count - 1 - n;
    fleet[3].setMatrixAt(at, new THREE.Matrix4().makeRotationY(turn).setPosition(x, 0.1, z));
    dress(fleet[3], at);
    steps.add(1, x, 0.12, z, 4.4, 8.6, 0xffffff, 0.8, { turn });
  });

  // ── The people ────────────────────────────────────────────────────────
  const people = [];
  const dogs = [];
  const stand = (x, y, z, turn, act, more) => people.push({ x, y, z, turn, act, phase: rand() * 6.28, speed: 1, ...more });
  const chat = (x, y, z, n) => {
    const from = rand() * 6.28;
    for (let i = 0; i < n; i++) {
      const a = from + (i / n) * 6.28 + (rand() - 0.5) * 0.4;
      const r = n > 2 ? 2.1 : 1.35;
      stand(x + Math.sin(a) * r, y, z + Math.cos(a) * r, a + Math.PI, TALK);
    }
  };
  for (const b of seen) {
    const y = paved(b);
    if (home && b.named) for (const [dx, dz] of SPOTS[b.named] ?? []) chat(b.c.x + dx, y, b.c.z + dz, 2 + Math.floor(rand() * 3));
    else if (rand() < 0.45) chat(b.c.x + (rand() - 0.5) * 26, y, b.c.z + edge - 1.9, 2 + Math.floor(rand() * 2));
    // Round the block, on the outside of the pavement.
    const walkers = b.named ? 3 : home ? 1 + Math.floor(rand() * 2) : Math.floor(rand() * 2.2);
    for (let i = 0; i < walkers; i++) {
      const way = rand() < 0.5 ? -1 : 1;
      const v = 2.6 + rand() * 1.4;
      const p = { t: rand() * 4, r: edge - 2.4 + rand() * 1.2, way, v, b, x: 0, y, z: 0, turn: null, act: WALK, phase: rand() * 6.28, speed: v * 1.75 };
      people.push(p);
      if (home ? i === 0 && ['stoop', 'cabstand', 'barber'].includes(b.named) : dogs.length < 4 && rand() < 0.08) dogs.push({ of: p, act: WALK, phase: rand() * 6, speed: 13, hat: 0 });
    }
  }
  const party = home && blocks.find((b) => b.i === 4 && b.j === 6);
  if (party) {
    // Cardboard on the pavement, a box as big as a suitcase, and somebody who can.
    const [x, y, z] = [party.c.x - 7, paved(party), party.c.z + 12.5];
    kit.box(7, 0.14, 5.4, 0xb98d55, x, y, z, false, 0.12);
    kit.box(3.4, 1.7, 1.1, 0xb9bec9, x - 0.4, y, z - 4.4);
    for (const s of [-1, 1]) kit.box(1.1, 1.1, 0.2, 0x1c1a22, x - 0.4 + s * 1.05, y + 0.25, z - 3.8);
    kit.box(0.7, 0.3, 0.2, 0xffb04a, x - 0.4, y + 1.15, z - 3.8, true);
    kit.box(3, 0.2, 0.3, 0x55596a, x - 0.4, y + 2, z - 4.4);
    stand(x, y + 0.14, z, 0, DANCE, { coat: 0xd8362c, hat: 1 });
    stand(x + 1, y + 0.14, z + 1, 0.4, DANCE, { coat: 0x39b0a8, hat: 3, x: x + 9.4, z: z - 0.4, y });
    for (const a of [-2.5, -1.75, -0.9, 0.85, 1.6, 2.4]) stand(x + Math.sin(a) * 5.4, y, z + Math.cos(a) * 4.2 - 0.6, a + Math.PI, STAND, { speed: 1.25 });
    if (night) still.add(POOL, x, y + 0.3, z, 20, 16, 0xffb060, 0.4);
  }
  const fire = home && blocks.find((b) => b.named === 'overpass');
  if (fire) for (const a of [-2.2, -0.9, 0.6, 1.9]) stand(fire.c.x + Math.sin(a) * 3.4, paved(fire), fire.c.z + 8 + Math.cos(a) * 3, a + Math.PI, STAND, { speed: 0.4 });

  // Everything but a boat ride away: the shoes of the crowd, darker than the ground.
  for (const p of people) p.shade = steps.add(POOL, p.x, p.y + 0.06, p.z, 3.6, 3, 0xffffff, 0.8);
  for (const d of dogs) d.shade = steps.add(POOL, 0, 0, 0, 2.2, 2.6, 0xffffff, 0.7);
  const crowd = makePeople({ scene, keep, clock, rand, night, people });
  const pack = makeDogs({ scene, keep, clock, night, dogs });
  const m = new THREE.Matrix4();
  const put = (mesh, n, p) => {
    mesh?.setMatrixAt(n, m.makeRotationY(p.turn).setPosition(p.x, p.y, p.z));
    steps.move(p.shade, p.x, p.y + 0.06, p.z);
  };
  const SIDES = [[1, 0, -1, 1], [0, -1, 1, 1], [-1, 0, 1, -1], [0, 1, -1, -1]];
  const stroll = (p, dt) => {
    p.t = (p.t + (p.way * p.v * dt) / (p.r * 2) + 4) % 4;
    const [dx, dz, ax, az] = SIDES[Math.floor(p.t)];
    const u = (p.t % 1) * 2;
    p.x = p.b.c.x + (ax + dx * u) * p.r;
    p.z = p.b.c.z + (az + dz * u) * p.r;
    const to = Math.atan2(dx * p.way, dz * p.way);
    // Round the corner in a step or two, not at once.
    const off = Math.atan2(Math.sin(to - p.turn), Math.cos(to - p.turn));
    p.turn = p.turn === null ? to : p.turn + off * Math.min(1, dt * 7);
  };

  // ── The air ───────────────────────────────────────────────────────────
  const puffs = [];
  const vents = Array.from({ length: home ? 7 : 9 }, () => {
    const s = lo + 1 + Math.floor(rand() * (hi - lo - 1));
    const across = lo + 1 + Math.floor(rand() * (hi - lo - 1));
    const off = 13 + rand() * 24;
    return rand() < 0.5 ? [line(s), line(across) + off] : [line(across) + off, line(s)];
  });
  for (const [x, z] of vents) {
    kit.post(1.2, 1.2, 0.08, 0x201d26, x, 0.06, z, false, 10);
    for (let i = 0; i < 12; i++) {
      puffs.push({ x: x + rand() - 0.5, y: 0.4, z, rise: 11 + rand() * 9, from: 1.2, to: 8 + rand() * 7, every: 5.6, seed: (i + rand() * 0.8) / 12, alpha: night ? 0.3 : 0.2, color: night ? 0xb7a3b4 : 0xe8ecf2, lean: 5 + rand() * 3 });
    }
  }
  if (night) {
    for (let i = 0; i < 7; i++) {
      const [x, z] = [home ? 27 + (rand() - 0.5) * 210 : (rand() - 0.5) * 2 * half, home ? (rand() - 0.5) * 170 : (rand() - 0.5) * 2 * half];
      puffs.push({ x, y: 9, z, rise: 5, from: 90, to: 130, every: 46, seed: i / 7, alpha: 0.1, color: i % 2 ? 0x9a5668 : 0xb0705a, lean: 26 });
    }
    wetGround({ air, keep, size: (half + street) * 2, half, pitch, street, high: 0x142046, low: 0x352b4e });
  }
  makeSteam({ air, keep, puffs });
  makeGrade({ air, keep, ...(night ? { middle: [1.26, 1.18, 1.1], edge: [0.62, 0.57, 0.84] } : { middle: [1.05, 1.03, 1], edge: [0.86, 0.84, 0.9] }) });
  makePigeons({
    scene, keep, clock, rand, night, each: 11,
    flocks: near.filter((b) => (home ? ['kim', 'dock9', 'cabstand'].includes(b.named) : rand() < 0.07)).map((b, i) => ({ x: b.c.x + 1, y: paved(b), z: b.c.z + edge - 4, up: 25, wide: 4.5, phase: 0.55 - i * 0.37 })),
  });
  const ride = !home ? null : makeTrain({ scene, keep, kit, z: line(3), from: line(0), to: line(8), clock, glows: railway, posts: Array.from({ length: 8 }, (_, i) => [-15, 0, 15].map((dx) => line(i) + pitch / 2 + dx)).flat() });

  air.lights(still);
  air.lights(moving);
  air.lights(railway, 18);
  air.shades(stains);
  air.shades(steps);

  let time = 0;
  /** `dt` in seconds. The city has a clock of its own: when `dt` is 0 nothing moves, however late it is. */
  function update(now, dt) {
    time += dt;
    clock.value = time;
    traffic.update(time, dt);
    for (const { car, mesh, at, lamps, shade, m: body } of cars) {
      mesh.setMatrixAt(at, body.makeRotationY(car.turn).setPosition(car.x, 0.1, car.z));
      stains.move(shade, car.x, 0.12, car.z, car.turn);
      const [sin, cos] = [Math.sin(car.turn), Math.cos(car.turn)];
      for (const [glow, side, up, ahead, brake] of lamps) {
        moving.move(glow, car.x + side * cos + ahead * sin, up, car.z - side * sin + ahead * cos, car.turn);
        if (brake) moving.dim(glow, 0.5 + car.brake);
        // Past the last street there is nothing to light.
        else if (up === 0.3) moving.dim(glow, 1 - THREE.MathUtils.smoothstep(Math.max(Math.abs(car.x + sin * 34), Math.abs(car.z + cos * 34)), half + street, half + street + 14));
      }
    }
    for (const [i, j, red, green] of signals) {
      const go = isGreen(time, i, j, 1);
      for (const g of red) moving.dim(g, go ? 0 : 1);
      for (const g of green) moving.dim(g, go ? 1 : 0);
    }
    for (const mesh of fleet) mesh.instanceMatrix.needsUpdate = true;
    people.forEach((p, n) => { if (p.way) stroll(p, dt); if (p.way || !time) put(crowd, n, p); });
    dogs.forEach((d, n) => {
      const { of } = d;
      Object.assign(d, { x: of.x + Math.sin(of.turn) * 3 + Math.cos(of.turn) * 1.1, y: of.y, z: of.z + Math.cos(of.turn) * 3 - Math.sin(of.turn) * 1.1, turn: of.turn });
      put(pack, n, d);
    });
    if (crowd) crowd.instanceMatrix.needsUpdate = true;
    if (pack) pack.instanceMatrix.needsUpdate = true;
    ride?.();
    for (const g of [moving, railway, stains, steps]) if (g.live) g.touch();
  }
  // Everybody is somewhere before the first picture.
  update(0, 0);
  return { update };
}
