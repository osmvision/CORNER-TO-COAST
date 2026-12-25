// The player's own streets, as the home view draws them: nine corners in three rows, each on a block
// lit in the colour of the gang that holds it, and the rest of the city in the mist until the player
// has a name there. Whose it is must be read from the light alone: nothing is written on the ground.
import * as THREE from 'three';
import { pavement } from '/js/brick.js';

/** The daylight of the home view: printed on the same paper as the map of the country. */
export const DAY = { mist: 0x17131f, road: '#8b8576', line: 'rgba(246,241,227,0.75)', kerb: 0xbdb39d, land: 0x17131f };

/** Where each corner stands on the city's grid, [column, row]; the eye looks from the high rows. */
export const CORNERS_AT = {
  dock9: [3, 3], barber: [4, 3], overpass: [5, 3],
  goldstar: [3, 4], rialto: [4, 4], cabstand: [5, 4],
  stoop: [3, 5], kim: [4, 5], shelter: [5, 5],
};
/** Pops's store and the precinct stand at the foot of the streets; the gang's places around them. */
export const PLACES_AT = {
  store: [3, 6], precinct: [5, 6], s0: [1, 5], s1: [7, 5], s2: [6, 1], s3: [3, 0], boss: [4, 1],
};
export const SUDS_AT = [4, 6];
/** Blocks in front of the streets, or beside them, stay low: nothing hides a corner. */
export const lowAt = (i, j) => j >= 6 || (j >= 3 && i >= 2);

function canvasOf(w, h) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  return [c, t];
}

const WHITE = new THREE.Color(0xffffff);
const DANGER = new THREE.Color(0xff2a1a);
const GOLD = new THREE.Color(0xffb52e);
const ASH = new THREE.Color(0x77708c);
const CHALK = new THREE.Color(0xd8d0e4);
/** Where what is not needed is put away. */
const NOWHERE = new THREE.Matrix4().makeScale(0, 0, 0);

const lamp = new THREE.Color();
/** The colour of a gang as light: the inks of the paper are too dark to glow. `least` is how pale it must be. */
export function neon(ink, least = 0.5, rich = 0.8) {
  const hsl = lamp.set(ink).getHSL({});
  return lamp.setHSL(hsl.h, hsl.s < 0.12 ? hsl.s : Math.max(hsl.s, rich), THREE.MathUtils.clamp(hsl.l, least, 0.6));
}
/** Green and yellow light looks far stronger than red and blue: this evens them out. */
const even = (c) => THREE.MathUtils.clamp((0.24 / (c.r * 0.21 + c.g * 0.72 + c.b * 0.07 + 0.01)) ** 1.05, 0.22, 1.2);

/** Hues that never look alike under neon, for a gang whose own colour is taken. */
const SPARE = ['#8a4dff', '#22c5e8', '#ff4fa0', '#e8382c', '#3d6bff', '#ff8a1f', '#35d07f'];
const hueOf = (c) => lamp.set(c).getHSL({}).h;
const between = (a, b) => { const d = Math.abs(hueOf(a) - hueOf(b)); return Math.min(d, 1 - d); };
/**
 * Two gangs of nearly the same colour cannot be told apart on the streets. The player keeps theirs,
 * and a gang too close to one already there burns in the spare colour furthest from all of them.
 */
export function tellApart(corners, own) {
  const seen = new Map([[own, own]]);
  for (const c of corners) {
    if (c.holder === 'open' || c.holder === 'you') continue;
    if (!seen.has(c.ink)) {
      const room = (ink) => Math.min(...[...seen.values()].map((o) => between(ink, o)));
      seen.set(c.ink, room(c.ink) > 0.11 ? c.ink : SPARE.reduce((a, b) => (room(b) > room(a) + 0.02 ? b : a)));
    }
    c.ink = seen.get(c.ink);
  }
}

/** The letter a gang goes by, without the little word in front of its name. */
export const initial = (who) => [...who.replace(/^((the|les|le|la)\s+|l['’])/i, '')][0]?.toUpperCase() ?? '';

const FOG = 320;
let smokes = null;
/** Smooth noise between 0 and 1 over a square of FOG pixels: 26 patches across it, and two smaller sizes of them. */
function clouds() {
  if (smokes) return smokes;
  smokes = new Float32Array(FOG * FOG);
  let by = 0.57;
  for (let n = 26; n < 120; n *= 2.1, by /= 2) {
    const w = Math.ceil(n) + 1;
    const dots = new Float32Array(w * w);
    for (let q = 0; q < dots.length; q++) { const v = Math.sin((q % w) * 127.1 + Math.floor(q / w) * 311.7) * 43758.5453; dots[q] = v - Math.floor(v); }
    const along = Array.from({ length: FOG }, (_, x) => { const t = (x / FOG) * n; const i = Math.floor(t); return [i, (t - i) ** 2 * (3 - 2 * (t - i))]; });
    for (let y = 0, q = 0; y < FOG; y++) {
      const [j, v] = along[y];
      for (let x = 0; x < FOG; x++, q++) {
        const [i, u] = along[x];
        const at = j * w + i;
        const top = dots[at] + (dots[at + 1] - dots[at]) * u;
        smokes[q] += by * (top + (dots[at + w] + (dots[at + w + 1] - dots[at + w]) * u - top) * v);
      }
    }
  }
  return smokes;
}

/**
 * Mist with a hole in it, clear up to `from` and thick past `to`. Its rim still catches the light of
 * the streets, violet and torn like smoke; behind that there is only the night.
 */
function mistTexture(from, to, torn = 0.09) {
  const size = FOG;
  const puffs = clouds();
  const [c, t] = canvasOf(size, size);
  const g = c.getContext('2d');
  const img = g.createImageData(size, size);
  const rgb = (hex) => [hex >> 16, (hex >> 8) & 255, hex & 255];
  const [dark, rim] = [rgb(DAY.mist), rgb(0x2f2348)];
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const [dx, dy] = [(x / size) * 2 - 1, (y / size) * 2 - 1];
      const smoke = puffs[y * size + x];
      const far = Math.hypot(dx, dy) * 0.55 + Math.max(Math.abs(dx), Math.abs(dy)) * 0.45 + (smoke - 0.5) * torn;
      const a = THREE.MathUtils.smootherstep(far, from, to);
      const deep = THREE.MathUtils.smoothstep(far, from, to + (to - from) * 0.55);
      const i = (y * size + x) * 4;
      for (let k = 0; k < 3; k++) img.data[i + k] = rim[k] * (0.75 + smoke * 0.5) * (1 - deep) + dark[k] * deep;
      img.data[i + 3] = a * 250;
    }
  }
  g.putImageData(img, 0, 0);
  return t;
}

/** How far the light of a block reaches past its kerb, onto the wet asphalt. */
const SPILL = 15;
/** Half of a block with its kerb, and how round its corners are. */
const HALF = 21.4;
const ROUND = 3;

/** Distance from the line around a block, below zero inside it. */
const beyond = (x, y) => {
  const [a, b] = [Math.abs(x) - HALF + ROUND, Math.abs(y) - HALF + ROUND];
  return Math.hypot(Math.max(a, 0), Math.max(b, 0)) + Math.min(Math.max(a, b), 0) - ROUND;
};

/** The light a neon line around the block throws on the ground, on both sides of it. */
function haloTexture() {
  const size = 256;
  const [c, t] = canvasOf(size, size);
  const g = c.getContext('2d');
  const img = g.createImageData(size, size);
  const reach = HALF + SPILL;
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const d = beyond(((x + 0.5) / size * 2 - 1) * reach, ((y + 0.5) / size * 2 - 1) * reach);
      const v = d > 0 ? Math.exp(-d / 3.4) * (1 - THREE.MathUtils.smoothstep(d, SPILL * 0.55, SPILL)) : Math.exp(d / 4) * 0.68 + 0.05;
      const i = (y * size + x) * 4;
      img.data[i] = img.data[i + 1] = img.data[i + 2] = 255 * Math.min(1, v) ** 0.4545;
      img.data[i + 3] = 255;
    }
  }
  g.putImageData(img, 0, 0);
  return t;
}

/** Points along the line around a block, the corners rounded. */
function outline() {
  const at = [];
  for (let q = 0; q < 4; q++) {
    for (let k = 0; k <= 5; k++) {
      const turn = ((q + k / 5) * Math.PI) / 2;
      const [sx, sz] = [[1, 1], [-1, 1], [-1, -1], [1, -1]][q];
      at.push([sx * (HALF - ROUND) + Math.cos(turn) * ROUND, sz * (HALF - ROUND) + Math.sin(turn) * ROUND]);
    }
  }
  return at;
}

const shape = (keep, p, c) => {
  const geo = keep(new THREE.BufferGeometry());
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
  if (c) geo.setAttribute('color', new THREE.BufferAttribute(new Float32Array(c), 3));
  return geo;
};

/** The tube of light itself: a flat band and the band that stands up from it, so it shows from any side. */
function tube(keep) {
  const line = outline();
  const p = [];
  const W = 0.42;
  line.forEach(([x, z], i) => {
    const [u, v] = line[(i + 1) % line.length];
    const [a, b] = [1 - W / HALF, 1 + W / HALF];
    p.push(x * a, 0.5, z * a, x * b, 0.5, z * b, u * b, 0.5, v * b, x * a, 0.5, z * a, u * b, 0.5, v * b, u * a, 0.5, v * a);
    p.push(x * b, -0.3, z * b, u * b, -0.3, v * b, u * b, 0.5, v * b, x * b, -0.3, z * b, u * b, 0.5, v * b, x * b, 0.5, z * b);
  });
  return shape(keep, p);
}

/** Light rising from the tube and dying in the air. One unit high: the matrix stretches it. */
function curtain(keep) {
  const line = outline();
  const [p, c] = [[], []];
  line.forEach(([x, z], i) => {
    const [u, v] = line[(i + 1) % line.length];
    // The side near the eye stays low, or it would lie over the shop window behind it.
    const [h, k] = [z, v].map((e) => (e > HALF - ROUND ? 0.4 : 1));
    for (const [y0, y1, l0, l1] of [[0, 0.35, 1, 0.34], [0.35, 1, 0.34, 0]]) {
      p.push(x, y0 * h, z, u, y0 * k, v, u, y1 * k, v, x, y0 * h, z, u, y1 * k, v, x, y1 * h, z);
      for (const l of [l0, l0, l1, l0, l1, l1]) c.push(l, l, l);
    }
  });
  return shape(keep, p, c);
}

/** What the line throws up the front of the building: strong at its foot, gone under the roof. */
function uplight(keep) {
  const [p, c] = [[], []];
  const [across, high] = [[-18.5, -13, 0, 13, 18.5], [0, 3, 7, 15]];
  const power = (i, j) => [0, 0.8, 1, 0.8, 0][i] * [1, 0.55, 0.2, 0][j];
  for (let i = 0; i < 4; i++) {
    for (let j = 0; j < 3; j++) {
      for (const [a, b] of [[0, 0], [1, 0], [1, 1], [0, 0], [1, 1], [0, 1]]) {
        p.push(across[i + a], high[j + b], 5.4);
        const l = power(i + a, j + b);
        c.push(l, l, l);
      }
    }
  }
  return shape(keep, p, c);
}

/** Nobody's block: a chalk line, broken. */
function dashes(keep) {
  const p = [];
  const n = 7;
  const step = (HALF * 2) / n;
  for (let q = 0; q < 4; q++) {
    for (let i = 0; i < n; i++) {
      const a = -HALF + step * (i + 0.2);
      const b = a + step * 0.6;
      const [r, s] = [HALF - 0.45, HALF + 0.45];
      const quad = [[a, s], [b, s], [b, r], [a, s], [b, r], [a, r]];
      for (const [x, z] of quad) p.push(...[[x, 0.2, z], [z, 0.2, -x], [-x, 0.2, -z], [-z, 0.2, x]][q]);
    }
  }
  return shape(keep, p);
}

/** The block changing hands: colour runs across it behind a bright edge, and a wave leaves for the streets. */
const SWEEP = {
  vertexShader: 'varying vec2 at; void main() { at = position.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }',
  fragmentShader: `varying vec2 at; uniform vec3 ink; uniform float run; uniform float wave; uniform float fade;
    void main() {
      vec2 q = abs(at) - ${(HALF - ROUND).toFixed(1)};
      float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - ${ROUND.toFixed(1)};
      float inside = 1.0 - smoothstep(-0.4, 0.4, d);
      float s = (at.x + at.y) / ${(HALF * 4).toFixed(1)} + 0.5;
      float front = run * 1.25 - 0.1;
      float fill = inside * smoothstep(front, front - 0.12, s) * fade;
      float edge = inside * exp(-abs(s - front) * 26.0) * step(0.001, run) * (1.0 - smoothstep(0.85, 1.0, run));
      float ring = exp(-abs(d - wave * ${SPILL}.0) * 0.55) * (1.0 - wave) * step(0.001, wave);
      vec3 hot = mix(ink, vec3(1.0), 0.6);
      gl_FragColor = vec4(ink * fill * 0.5 + hot * edge * 1.5 + hot * ring * 0.7, 1.0);
      #include <colorspace_fragment>
    }`,
};

/**
 * Everything that changes on the streets. `corners`: [{id, holder, who, ink, contested, take, next,
 * b}], b.c the middle of the block.
 */
export function dressHome({ scene, keep, corners, block }) {
  const N = corners.length;
  const many = (geo, mat, order = 0) => {
    const mesh = keep(new THREE.InstancedMesh(geo, keep(mat), N));
    for (let i = 0; i < N; i++) mesh.setColorAt(i, new THREE.Color(0));
    mesh.frustumCulled = false;
    mesh.renderOrder = order;
    scene.add(mesh);
    return mesh;
  };
  const light = (more) => new THREE.MeshBasicMaterial({ transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, fog: false, ...more });

  const stone = many(keep(new THREE.BoxGeometry(block + 3, 1.6, block + 3)), new THREE.MeshLambertMaterial());
  const pads = many(keep(new THREE.PlaneGeometry(block - 1.5, block - 1.5).rotateX(-Math.PI / 2)), new THREE.MeshLambertMaterial({ map: pavement().t }));
  stone.receiveShadow = pads.receiveShadow = true;
  const reach = (HALF + SPILL) * 2;
  const halos = many(keep(new THREE.PlaneGeometry(reach, reach).rotateX(-Math.PI / 2)), light({ map: keep(haloTexture()) }), 1);
  const tubes = many(tube(keep), new THREE.MeshBasicMaterial({ side: THREE.DoubleSide, fog: false }));
  const chalk = many(dashes(keep), new THREE.MeshBasicMaterial({ side: THREE.DoubleSide, fog: false }));
  const curtains = many(curtain(keep), light({ vertexColors: true, side: THREE.DoubleSide }), 2);

  const fronts = many(uplight(keep), light({ vertexColors: true }), 2);

  // The colours of a gang hang from a pole over the side street, where they hide nothing.
  const [TOP, LOW] = [19.5, 7];
  const poles = many(keep(new THREE.CylinderGeometry(0.32, 0.42, 21, 6).translate(0, 10.5, 0)), new THREE.MeshLambertMaterial());
  const cloth = keep(new THREE.PlaneGeometry(8.4, 12.6).translate(4.5, -6.3, 0));
  const flags = new Map();
  function flagOf(c) {
    const ours = c.holder === 'you';
    const key = `${c.ink}|${c.who}|${ours}`;
    if (flags.has(key)) return flags.get(key);
    const [cv, t] = canvasOf(128, 192);
    const g = cv.getContext('2d');
    // Cut like a swallow's tail at the bottom.
    g.beginPath();
    g.moveTo(0, 0); g.lineTo(128, 0); g.lineTo(128, 192); g.lineTo(64, 158); g.lineTo(0, 192);
    g.closePath();
    g.clip();
    // The player's own in the full colour of the gang; the others fly black, with their colour on it.
    const colour = `#${neon(c.ink, ours ? 0.42 : 0.56, 0.62).getHexString()}`;
    const [cloth, sign] = ours ? [colour, '#fff6df'] : ['#1a1424', colour];
    g.fillStyle = cloth; g.fillRect(0, 0, 128, 192);
    const shade = g.createLinearGradient(0, 0, 128, 0);
    [[0, 0.4], [0.2, 0], [0.45, 0.18], [0.7, 0], [1, 0.3]].forEach(([k, a]) => shade.addColorStop(k, `rgba(10,6,20,${a})`));
    g.fillStyle = shade; g.fillRect(0, 0, 128, 192);
    g.strokeStyle = g.fillStyle = sign;
    g.lineWidth = 16;
    g.stroke();
    const type = (px) => { g.font = `900 ${px}px "Playfair Display", Georgia, serif`; };
    type(116);
    type(Math.min(116, (116 * 84) / g.measureText(initial(c.who)).width));
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    g.fillText(initial(c.who), 64, 82);
    const mat = keep(new THREE.MeshBasicMaterial({ map: keep(t), side: THREE.DoubleSide, alphaTest: 0.5, fog: false }));
    flags.set(key, mat);
    return mat;
  }

  const ink = new THREE.Color();
  const tint = new THREE.Color();
  const spot = new THREE.Matrix4();
  let mode = 'control';
  let hot = null;
  const top = () => Math.max(1, ...corners.map((c) => c.take ?? 0));
  /** The light of a corner in this mode of the map: its colour in `ink`, and how strong it burns. */
  function lightOf(c) {
    if (mode === 'pressure') { ink.copy(c.contested ? DANGER : ASH); return c.contested ? 1.25 : 0.14; }
    if (mode === 'money') { const k = ((c.take ?? 0) / top()) ** 1.7; ink.copy(ASH).lerp(GOLD, Math.min(1, k * 1.8)); return 0.08 + k * 0.92; }
    if (c.holder === 'open') { ink.copy(c.next ? GOLD : CHALK); return 0; }
    ink.copy(neon(c.ink));
    return even(ink) * (c.holder === 'you' ? 1.15 : 0.9);
  }

  /** Lights corner `i`. `burn` 0 to 1 is how much of its light is on, `rise` how high the light stands. */
  function paint(i, burn = 1, rise = 1) {
    const c = corners[i];
    let power = lightOf(c) * burn;
    const lit = power > 0;
    if (hot === c.id) power = Math.max(power * 1.45, 0.4);
    if (c.contested && mode !== 'money') ink.lerp(DANGER, c.beat ?? 0.5);
    const { x, z } = c.b.c;
    pads.setColorAt(i, tint.set(0x8d86ab).lerp(ink, lit ? 0.3 : 0).multiplyScalar(hot === c.id ? 1 : lit ? 0.72 : 0.6));
    stone.setColorAt(i, tint.set(0x6c6684).lerp(ink, lit ? 0.35 : 0));
    halos.setColorAt(i, tint.copy(ink).multiplyScalar(power * 0.62));
    curtains.setColorAt(i, tint.copy(ink).multiplyScalar(Math.min(1.4, power * 0.42 * (rise > 1 ? 2 : 1))));
    curtains.setMatrixAt(i, spot.makeScale(1, 9 * rise, 1).setPosition(x, 2, z));
    fronts.setColorAt(i, tint.copy(ink).multiplyScalar(power * 0.3));
    tubes.setColorAt(i, tint.copy(ink).lerp(WHITE, 0.32).multiplyScalar(Math.min(1.15, 0.25 + power)));
    tubes.setMatrixAt(i, lit ? spot.makeTranslation(x, 1.6, z) : NOWHERE);
    chalk.setColorAt(i, tint.copy(ink).multiplyScalar(hot === c.id ? 1 : c.next ? 0.9 : 0.45));
    chalk.setMatrixAt(i, lit ? NOWHERE : spot.makeTranslation(x, 1.6, z));
    for (const m of [pads, stone, halos, curtains, fronts, tubes, chalk]) m.instanceColor.needsUpdate = true;
    for (const m of [curtains, tubes, chalk]) m.instanceMatrix.needsUpdate = true;
  }

  function hang(c, i) {
    const held = c.holder !== 'open';
    c.cloth.visible = held;
    if (held) c.cloth.material = flagOf(c);
    poles.setMatrixAt(i, held ? spot.makeTranslation(c.pole) : NOWHERE);
    poles.instanceMatrix.needsUpdate = true;
  }

  corners.forEach((c, i) => {
    const { x, z } = c.b.c;
    stone.setMatrixAt(i, spot.makeTranslation(x, 0.8, z));
    pads.setMatrixAt(i, spot.makeTranslation(x, 1.64, z));
    halos.setMatrixAt(i, spot.makeTranslation(x, 1.8, z));
    fronts.setMatrixAt(i, spot.makeTranslation(x, 1.6, z));
    poles.setColorAt(i, tint.set(0x4a4458));
    c.cloth = new THREE.Mesh(cloth, null);
    c.pole = new THREE.Vector3(x + HALF - 0.6, 1.6, z + HALF - 5);
    c.cloth.position.copy(c.pole).setY(TOP);
    scene.add(c.cloth);
    c.shown = null;
  });

  // One of each is enough: corners change hands one at a time.
  const sweep = new THREE.Mesh(keep(new THREE.PlaneGeometry(reach, reach)), keep(new THREE.ShaderMaterial({
    ...SWEEP, uniforms: { ink: { value: new THREE.Color() }, run: { value: 0 }, wave: { value: 0 }, fade: { value: 1 } },
    transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
  })));
  sweep.rotation.x = -Math.PI / 2;
  sweep.renderOrder = 3;
  sweep.visible = false;
  scene.add(sweep);

  /** The look of a corner as it is now, at once. */
  function settle(c) {
    const i = corners.indexOf(c);
    c.shown = { holder: c.holder, who: c.who };
    if (c.turn) { c.turn = null; sweep.visible = false; }
    c.cloth.position.y = TOP;
    hang(c, i);
    paint(i);
  }

  function setCorners(list) {
    let changed = false;
    for (const c of corners) {
      const now = list.find((x) => x.id === c.id);
      if (!now) continue;
      // A corner that changed hands keeps its old colours until the player is looking: see `flip`.
      if (c.shown && c.shown.holder !== now.holder) { Object.assign(c, now); c.late ??= performance.now(); continue; }
      Object.assign(c, now);
      c.late = null;
      settle(c);
      changed = true;
    }
    return changed;
  }

  const FLIP = 2100;
  /** The corner changes hands before the player's eyes: the old light dies, the new one runs across the block. */
  function flip(id, now) {
    const c = corners.find((x) => x.id === id);
    if (!c?.shown || c.shown.holder === c.holder) return null;
    for (const other of corners) if (other.turn) settle(other);
    c.late = null;
    c.turn = { start: now, raised: false };
    sweep.position.set(c.b.c.x, 2, c.b.c.z);
    lightOf(c);
    sweep.material.uniforms.ink.value.copy(ink);
    return c;
  }

  const span = (t, a, b) => THREE.MathUtils.clamp((t - a) / (b - a), 0, 1);
  function turning(c, i, t) {
    const u = sweep.material.uniforms;
    const held = c.holder !== 'open';
    // Lights out first: only what stood there before knows its colour, so it is simply dark.
    const run = span(t, 0.2, 0.55);
    u.run.value = run;
    u.wave.value = held ? span(t, 0.46, 0.95) : 0;
    u.fade.value = 1 - span(t, 0.55, 1);
    sweep.visible = t > 0.2;
    const up = span(t, 0.42, 0.56);
    const down = span(t, 0.56, 1);
    paint(i, held ? up * (1 + (1 - down) * 0.35) : 0, 1 + up * (1 - down) ** 2 * 2.6);
    if (t < 0.25) c.cloth.position.y = TOP - (TOP - LOW) * (t / 0.25) ** 2;
    else {
      if (!c.turn.raised) { c.turn.raised = true; hang(c, i); }
      const k = 1 - span(t, 0.45, 0.85);
      c.cloth.position.y = LOW + (TOP - LOW) * (1 - k * k * k);
    }
  }

  const plane = (size, tex, x, z, order) => {
    const mesh = new THREE.Mesh(keep(new THREE.PlaneGeometry(size, size)), keep(new THREE.MeshBasicMaterial({ map: keep(tex), transparent: true, depthWrite: false, depthTest: false, fog: false })));
    mesh.rotation.x = -Math.PI / 2;
    mesh.position.set(x, 2, z);
    mesh.renderOrder = order;
    scene.add(mesh);
    return mesh;
  };
  const mist = plane(1700, mistTexture(0.125, 0.235), 27, 36, 20);
  // Past the last street the city melts into the night.
  plane(3400, mistTexture(0.15, 0.23, 0.03), 0, 0, 19);
  let lift = null;
  /** Clears the mist for good; `now` plays it. */
  function clearMist(now) {
    if (!mist.visible || lift) return;
    if (now) lift = { start: now };
    else mist.visible = false;
  }

  /** `true` while something is still moving. */
  function update(now, still) {
    let busy = false;
    corners.forEach((c, i) => {
      // Nobody came to look at it: the map must not lie for long.
      if (c.late && now - c.late > 30000) { c.late = null; settle(c); }
      c.cloth.rotation.y = still ? 0.1 : 0.06 + Math.sin(now / 620 + c.b.c.x) * 0.16;
      if (c.contested && !c.turn && !c.late) { c.beat = still ? 0.6 : 0.5 + Math.sin(now / 280) * 0.5; paint(i); }
      if (!c.turn) return;
      busy = true;
      const t = still ? 1 : (now - c.turn.start) / FLIP;
      if (t >= 1) settle(c); else turning(c, i, t);
    });
    if (lift) {
      busy = true;
      const t = Math.min(1, (now - lift.start) / 1700);
      mist.scale.setScalar(1 + t * 2.2);
      mist.material.opacity = 1 - t * t;
      if (t >= 1 || still) { mist.visible = false; lift = null; }
    }
    return busy;
  }

  const again = () => corners.forEach((c, i) => { if (!c.turn && !c.late) paint(i); });
  function setMode(next) {
    if (mode === next) return;
    mode = next;
    again();
  }

  /** The corner under the pointer lights up. */
  function point(id) {
    if (hot === id) return;
    hot = id;
    again();
  }

  setCorners(corners.map((c) => ({ ...c })));
  return { setCorners, setMode, flip, clearMist, update, point };
}
