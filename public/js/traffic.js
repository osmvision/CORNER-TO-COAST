// Cars that keep their lane, stop at the lights, and turn right at a corner. Nobody leaves: the outer
// streets are one way, so everybody comes round again and no car ever appears out of nothing.

import * as THREE from 'three';
import { propGeometry } from '/js/brick.js';

/** How far a lane is from the middle of the street, and where a turn begins and ends, from the middle of a crossing. */
export const LANE = 2.4;
const BEND = 8;
const RADIUS = BEND - LANE;
const ARC = (RADIUS * Math.PI) / 2;
/** The middle of a car waiting behind the zebra, and the room one car takes in a queue. */
const STOP = 16.5;
const ROOM = 9.4;

/** The lights change every eight seconds; `axis` 0 is the traffic along x. */
export function isGreen(time, i, j, axis) {
  const t = (time + ((i + j) % 2) * 8 + axis * 8) % 16;
  return t < 6.6;
}

/** `line(s)` is the middle of street `s`, from `lo` to `hi`. `fast(n)` gives the speed of car `n`. */
export function makeTraffic({ rand, lo, hi, line, count, fast }) {
  const cars = [];
  const oneWay = (axis, s) => (s === lo ? (axis ? -1 : 1) : s === hi ? (axis ? 1 : -1) : 0);
  const gapTo = (axis, s, dir, p, me) => {
    let gap = 1e9;
    let who = null;
    for (const c of cars) {
      if (c === me || c.axis !== axis || c.s !== s || c.dir !== dir || c.p < p || c.p - p >= gap) continue;
      gap = c.p - p;
      who = c;
    }
    return [gap, who];
  };
  const plan = (c) => {
    const last = c.dir > 0 ? c.next >= hi : c.next <= lo;
    c.turning = last || rand() < 0.22;
  };
  for (let n = 0, tries = 0; n < count && tries < 4000; tries++) {
    const axis = rand() < 0.5 ? 0 : 1;
    const s = lo + Math.floor(rand() * (hi - lo + 1));
    const dir = oneWay(axis, s) || (rand() < 0.5 ? 1 : -1);
    const from = lo + Math.floor(rand() * (hi - lo));
    // Between two crossings, never on one.
    const p = dir * (line(from) + 20 + rand() * 14);
    if (cars.some((c) => c.axis === axis && c.s === s && c.dir === dir && Math.abs(c.p - p) < ROOM + 2)) continue;
    const c = { axis, s, dir, p, v: 0, top: fast(n), next: dir > 0 ? from + 1 : from, bend: 0, brake: 0, x: 0, z: 0, turn: 0 };
    plan(c);
    cars.push(c);
    n++;
  }

  function drive(c, time, dt) {
    let [gap, ahead] = gapTo(c.axis, c.s, c.dir, c.p, c);
    gap -= ROOM;
    let top = c.top;
    if (!c.bend) {
      const cross = c.dir * line(c.next);
      const wait = cross - STOP - c.p;
      if (wait > -1) {
        const [i, j] = c.axis ? [c.s, c.next] : [c.next, c.s];
        let go = isGreen(time, i, j, c.axis);
        if (c.turning) {
          // Into the other street only when there is room for one more.
          const [axis, dir] = c.axis ? [0, -c.dir] : [1, c.dir];
          const p = dir * line(c.s) + BEND;
          go &&= !cars.some((o) => o.axis === axis && o.s === c.next && o.dir === dir && o.p > p - 24 && o.p < p + ROOM);
        } else if (ahead && ahead.v < 4 && ahead.p > cross - 8 && ahead.p < cross + BEND + ROOM + 2) go = false;
        if (!go) gap = Math.min(gap, wait);
      }
      if (c.turning && cross - c.p < 26) top = Math.min(top, 15);
    } else top = 15;
    const want = Math.min(top, Math.sqrt(Math.max(0, gap - 0.4) * 44));
    const push = Math.max(-75 * dt, Math.min(20 * dt, want - c.v));
    c.v = Math.max(0, c.v + push);
    if (gap <= 0) c.v = 0;
    const slowing = c.v < want - 1 ? 0 : push < -3 * dt || c.v < 1 ? 1 : 0;
    c.brake += (slowing - c.brake) * Math.min(1, dt * 7);
    c.p += c.v * dt;
    if (c.bend) {
      c.bend = Math.max(0, c.bend - c.v * dt);
      return;
    }
    const cross = c.dir * line(c.next);
    if (c.turning && c.p >= cross - BEND) {
      const over = c.p - (cross - BEND);
      const [axis, dir] = c.axis ? [0, -c.dir] : [1, c.dir];
      const from = c.s;
      Object.assign(c, { axis, dir, s: c.next, next: from + dir, bend: ARC - over, p: dir * line(from) + BEND - ARC + over });
      plan(c);
    } else if (c.p > cross + BEND) {
      c.next += c.dir;
      plan(c);
    }
  }

  function place(c) {
    const mid = line(c.s);
    const along = c.dir * c.p;
    if (!c.bend) {
      // On the right of the street, whichever way it goes.
      const side = mid + (c.axis ? -c.dir : c.dir) * LANE;
      c.x = c.axis ? side : along;
      c.z = c.axis ? along : side;
      c.turn = c.axis ? (c.dir > 0 ? 0 : Math.PI) : (c.dir * Math.PI) / 2;
      return;
    }
    // The bend: `r` is where the car is going, `f` where it came from.
    const [rx, rz] = c.axis ? [0, c.dir] : [c.dir, 0];
    const [fx, fz] = [rz, -rx];
    const a = (1 - c.bend / ARC) * (Math.PI / 2);
    const start = c.dir * (c.p + c.bend - BEND);
    const [ix, iz] = c.axis ? [mid, start] : [start, mid];
    const [sin, cos] = [Math.sin(a), Math.cos(a)];
    c.x = ix - fx * BEND + rx * BEND + (fx * sin - rx * cos) * RADIUS;
    c.z = iz - fz * BEND + rz * BEND + (fz * sin - rz * cos) * RADIUS;
    c.turn = Math.atan2(fx * cos + rx * sin, fz * cos + rz * sin);
  }

  function update(time, dt) {
    if (dt) for (const c of cars) drive(c, time, dt);
    for (const c of cars) place(c);
  }
  // The day started before anybody looked.
  for (let t = -20; t < 0; t += 0.08) update(t + 32, 0.08);
  return { cars, update };
}

const cache = new Map();
/** A car whose paint can be changed alone: `skin` marks the panels, and the glass is dark as it is at night. */
export function carGeometry(name, night) {
  const key = name + night;
  if (cache.has(key)) return cache.get(key);
  const geo = propGeometry(name).clone();
  const { position, color } = geo.attributes;
  const skin = new Float32Array(color.count);
  const own = name === 'sedan' || name === 'stationwagon';
  for (let i = 0; own && i < color.count; i += 3) {
    const [r, g, b] = [color.getX(i), color.getY(i), color.getZ(i)];
    const high = (position.getY(i) + position.getY(i + 1) + position.getY(i + 2)) / 3;
    const green = g > 0.1 && g > r * 1.5;
    const glass = high > 1.25 && !green && Math.max(r, g, b) < 0.35;
    if (!glass && !green && r < 0.35) continue;
    const by = green ? Math.min(0.8, g * 2.6) : r * 1.15;
    for (let v = i; v < i + 3; v++) {
      if (glass) color.setXYZ(v, ...(night ? [0.035, 0.045, 0.1] : [0.1, 0.16, 0.22]));
      else { color.setXYZ(v, by, by, by); skin[v] = 1; }
    }
  }
  geo.setAttribute('skin', new THREE.BufferAttribute(skin, 1));
  cache.set(key, geo);
  return geo;
}

/** The paint of all cars: it catches the light of the street, or a car would be a dark box in the evening. */
export function carPaint(night) {
  const paint = new THREE.MeshLambertMaterial({ vertexColors: true });
  paint.onBeforeCompile = (s) => {
    s.vertexShader = s.vertexShader
      .replace('#include <common>', '#include <common>\nattribute float skin;')
      .replace('#include <color_vertex>', '#include <color_vertex>\n#ifdef USE_INSTANCING_COLOR\nvColor.rgb = color.rgb * mix(vec3(1.0), instanceColor.rgb, skin);\n#endif');
    s.fragmentShader = s.fragmentShader.replace('#include <emissivemap_fragment>', `totalEmissiveRadiance += diffuseColor.rgb * ${night ? '0.4' : '0.06'};`);
  };
  paint.customProgramCacheKey = () => `paint${night}`;
  return paint;
}
