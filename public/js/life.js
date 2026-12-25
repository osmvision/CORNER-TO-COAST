// What moves in a city: the lamps at the crossings, the traffic, the law, and the people on the pavements.
import * as THREE from 'three';
import { PEOPLE, personGeometry, propGeometry } from '/js/brick.js';
import { PAINTS } from '/js/places.js';

const RED = 0xe0261d;

/**
 * `blocks`: [{i, j, c: the middle, named, site}]. `makeGlows(positions, color, size, opacity)` draws many
 * glows at once. The city is a square of `grid` blocks, `pitch` apart, from -`half` to `half`.
 */
export function makeLife({ scene, keep, kit, rand, home, night, blocks, heat, makeGlows, half, grid, pitch, block, street }) {
  // Street lamps at the crossings.
  const lamps = [];
  for (let i = 0; i <= grid; i++) {
    for (let j = 0; j <= grid; j++) {
      if (rand() < 0.35) continue;
      const [x, z] = [-half - street + i * pitch, -half + j * pitch];
      kit.prop('streetlight', x - 2, 1, z + 2, 0);
      lamps.push(x + 1.6, 10.6, z + 2);
      if (rand() < 0.4) kit.prop('trafficlight', x - 1.6, 1, z - street - 1.6, Math.PI);
      if (rand() < 0.4) kit.prop('firehydrant', x - 1.8, 1, z + 12, 0);
    }
  }

  makeGlows(lamps, night ? 0xffb760 : 0xffe9c8, night ? 26 : 12, night ? 0.55 : 0.25);

  // Traffic, and the law in proportion to the heat.
  const cars = [];
  const cops = Math.min(8, 1 + Math.floor(heat / 12));
  const lanes = grid + 1;
  // Police cars, cabs, and everybody else in the paint of the day.
  const cabs = 5;
  const paint = keep(new THREE.MeshLambertMaterial({ vertexColors: true }));
  const fleet = [['police', cops], ['taxi', cabs], ['sedan', 22 - cabs]].map(([name, count]) => {
    const mesh = new THREE.InstancedMesh(propGeometry(name), paint, count);
    keep(mesh);
    mesh.frustumCulled = false;
    scene.add(mesh);
    return mesh;
  });
  const carAt = (n) => (n < cops ? [fleet[0], n] : n < cops + cabs ? [fleet[1], n - cops] : [fleet[2], n - cops - cabs]);
  for (let n = 0; n < 22 + cops; n++) {
    const cop = n < cops;
    const alongX = rand() < 0.5;
    const lane = Math.floor(rand() * lanes);
    const dir = rand() < 0.5 ? 1 : -1;
    const [mesh, at] = carAt(n);
    if (mesh === fleet[2]) mesh.setColorAt(at, new THREE.Color(PAINTS[Math.floor(rand() * PAINTS.length)]));
    const turn = alongX ? (dir > 0 ? Math.PI / 2 : -Math.PI / 2) : (dir > 0 ? 0 : Math.PI);
    cars.push({
      alongX, dir, sin: Math.sin(turn), cos: Math.cos(turn), body: new THREE.Matrix4().makeRotationY(turn),
      offset: -half - street / 2 + lane * pitch + (dir > 0 ? 3 : -3),
      t: rand() * (half * 2 + 80) - half - 40,
      speed: (cop ? 70 : 30 + rand() * 30),
    });
  }

  // People on the pavements: they walk around their block, and some stand and talk.
  const crowd = Array.from({ length: PEOPLE }, (_, n) => {
    const mesh = new THREE.InstancedMesh(personGeometry(n), paint, 11);
    keep(mesh);
    mesh.frustumCulled = false;
    scene.add(mesh);
    return mesh;
  });
  const near = blocks.filter((b) => !home || (b.i >= 2 && b.i <= 6 && b.j >= 2 && b.j <= 6));
  const walkers = Array.from({ length: PEOPLE * 11 }, (_, n) => {
    const b = near[Math.floor(rand() * near.length)];
    return { n, c: b.c, t: rand() * 4, y: b.named ? 1.7 : 1.2, r: block / 2 - 2.6 + rand() * 1.4, pace: (rand() < 0.5 ? -1 : 1) * (rand() < 0.3 ? 0 : 0.05 + rand() * 0.04), turn: rand() * 6, m: new THREE.Matrix4() };
  });
  const SIDES = [[1, 0, -1, 1], [0, -1, 1, 1], [-1, 0, 1, -1], [0, 1, -1, -1]];
  function walk(now, dt) {
    for (const p of walkers) {
      p.t = (p.t + p.pace * dt + 4) % 4;
      const [dx, dz, ax, az] = SIDES[Math.floor(p.t)];
      const u = (p.t % 1) * 2;
      const turn = p.pace ? Math.atan2(dx * p.pace, dz * p.pace) : p.turn;
      p.m.makeRotationY(turn).setPosition(p.c.x + (ax + dx * u) * p.r, p.y + (p.pace ? Math.abs(Math.sin(now / 130 + p.turn)) * 0.18 : 0), p.c.z + (az + dz * u) * p.r);
      crowd[p.n % PEOPLE].setMatrixAt(Math.floor(p.n / PEOPLE), p.m);
    }
    for (const mesh of crowd) mesh.instanceMatrix.needsUpdate = true;
  }

  const none = (n) => new Float32Array(n * 3);
  // Headlights, tail lights, and the two lamps on a police car: [cloud, sideways, up, ahead].
  const lights = [
    [makeGlows(none(cars.length), 0xfff2d0, 7, 0.9), 0, 1.6, 3.6],
    [makeGlows(none(cars.length), RED, 4, 0.8), 0, 1.6, -3.4],
    [makeGlows(none(cops), 0xff2020, 12), -1, 3.4, 0],
    [makeGlows(none(cops), 0x2a6bff, 12), 1, 3.4, 0],
  ];

  /** `now` in milliseconds and `dt` in seconds, both standing still when the player asked for no motion. */
  function update(now, dt) {
    for (let n = 0; n < cars.length; n++) {
      const c = cars[n];
      c.t += c.dir * c.speed * dt;
      const span = half + 40;
      if (c.t > span) c.t = -span;
      if (c.t < -span) c.t = span;
      const x = c.alongX ? c.t : c.offset;
      const z = c.alongX ? c.offset : c.t;
      const [mesh, i] = carAt(n);
      mesh.setMatrixAt(i, c.body.setPosition(x, 0.1, z));
      for (const [cloud, side, up, ahead] of lights) {
        const at = cloud.geometry.attributes.position;
        if (n < at.count) at.setXYZ(n, x + side * c.cos + ahead * c.sin, up, z - side * c.sin + ahead * c.cos);
      }
    }
    for (const mesh of fleet) mesh.instanceMatrix.needsUpdate = true;
    walk(now, dt);
    for (const l of lights) l[0].geometry.attributes.position.needsUpdate = true;
    const on = Math.floor(now / 180) % 2 === 0;
    lights[2][0].material.opacity = on ? 1 : 0.15;
    lights[3][0].material.opacity = on ? 0.15 : 1;
  }
  return { update };
}
