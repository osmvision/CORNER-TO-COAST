// The people of the pavements, dressed for 1980, their dogs, and the pigeons. Everybody is one draw call:
// the same body for all, each with its own clothes and its own hat, and the limbs swing on the graphics card.
import * as THREE from 'three';

const COATS = [0xd8362c, 0xf0b428, 0x3f86c9, 0xf1e6cf, 0x2f8a58, 0xe8772e, 0xd9659a, 0x7a4fb0, 0x5a3826, 0x2c2a36, 0x39b0a8, 0xc7c9d2];
const PANTS = [0x38507e, 0x2b3a5e, 0x26242e, 0x6b4a34, 0xb9a67c, 0x8f2f2a, 0x4a6a94];
const SKINS = [0x8a5a3c, 0xe0ac86, 0x5f3d2a, 0xc98f68, 0xf0c8a4, 0x74492f];
const HAIR = [0x17120f, 0x2a1b14, 0x4a2f1c, 0x17120f, 0xa9713a];
/** What somebody is doing. */
export const [WALK, TALK, DANCE, STAND] = [0, 1, 2, 3];
/** The hats: a cap, a round head of hair, a flat hat with a band, short hair. */
const [CAP, AFRO, FLAT, SHORT] = [1, 2, 3, 4];
export const TALL = 4.7;

/** Puts pieces together. Each is [geometry, colour slot, limb, hat]: slots are coat, trousers, skin, hat, shoes, stripe. */
function assemble(pieces) {
  const flat = pieces.map(([g, ...part]) => [g.index ? g.toNonIndexed() : g, part]);
  const total = flat.reduce((n, [g]) => n + g.attributes.position.count, 0);
  const position = new Float32Array(total * 3);
  const part = new Float32Array(total * 3);
  let o = 0;
  for (const [g, p] of flat) {
    position.set(g.attributes.position.array, o * 3);
    for (let i = 0; i < g.attributes.position.count; i++) part.set(p, (o + i) * 3);
    o += g.attributes.position.count;
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.BufferAttribute(position, 3));
  geo.setAttribute('part', new THREE.BufferAttribute(part, 3));
  geo.computeVertexNormals();
  return geo;
}
const box = (w, h, d, x, y, z) => new THREE.BoxGeometry(w, h, d).translate(x, y, z);

const body = () => {
  const list = [];
  for (const s of [1, -1]) {
    const [leg, arm] = s > 0 ? [1, 3] : [2, 4];
    list.push(
      [box(0.5, 1.45, 0.58, s * 0.31, 1.1, 0), 1, leg, 0],
      [box(0.52, 0.38, 0.9, s * 0.31, 0.19, 0.13), 4, leg, 0],
      [box(0.4, 1.15, 0.46, s * 0.87, 2.65, 0), 0, arm, 0],
      [box(0.34, 0.34, 0.36, s * 0.87, 1.94, 0), 2, arm, 0],
    );
  }
  const chest = new THREE.CylinderGeometry(0.72, 0.6, 1.6, 6).rotateY(Math.PI / 6).scale(1, 1, 0.66).translate(0, 2.5, 0);
  list.push(
    [chest, 0, 0, 0],
    [box(1.24, 0.22, 0.86, 0, 2.62, 0), 5, 0, 0],
    [new THREE.SphereGeometry(0.58, 7, 4).scale(0.92, 1.06, 0.96).translate(0, 3.86, 0.02), 2, 5, 0],
    [new THREE.CylinderGeometry(0.5, 0.6, 0.42, 6).translate(0, 4.34, -0.02), 3, 5, CAP],
    [box(0.84, 0.12, 0.6, 0, 4.2, 0.66), 3, 5, CAP],
    [new THREE.IcosahedronGeometry(0.86, 0).translate(0, 4.2, -0.16), 3, 5, AFRO],
    [new THREE.CylinderGeometry(0.46, 0.52, 0.4, 5).translate(0, 4.42, 0), 3, 5, FLAT],
    [new THREE.CylinderGeometry(0.86, 0.86, 0.1, 7).translate(0, 4.24, 0), 3, 5, FLAT],
    [new THREE.CylinderGeometry(0.4, 0.62, 0.5, 5).translate(0, 4.26, -0.1), 3, 5, SHORT],
  );
  return assemble(list);
};

const dog = () => assemble([
  [box(0.7, 0.75, 1.9, 0, 1.15, 0), 0, 0, 0],
  [box(0.62, 0.66, 0.8, 0, 1.75, 1.15), 0, 5, 0],
  [box(0.34, 0.3, 0.45, 0, 1.6, 1.7), 3, 5, 0],
  [box(0.7, 0.3, 0.2, 0, 2.15, 1), 3, 5, 0],
  [box(0.18, 0.75, 0.2, 0, 1.75, -1), 0, 0, 0],
  ...[[0.22, 0.7, 1], [-0.22, 0.7, 2], [0.22, -0.7, 2], [-0.22, -0.7, 1]].map(([x, z, leg]) => [box(0.22, 0.85, 0.26, x, 0.42, z), 0, leg, 0]),
]);

/** Swings what `part.y` names around its joint, before the instance is put in its place. */
const MOVES = `
attribute vec3 part; attribute vec3 dyeA; attribute vec3 dyeB; attribute vec3 dyeC; attribute vec3 dyeD; attribute vec4 act;
uniform float time; varying vec3 vDye;
mat2 swing(float a) { float s = sin(a), c = cos(a); return mat2(c, s, -s, c); }
void bend(inout vec3 p, inout vec3 n, float a, float y) { mat2 m = swing(a); p.y -= y; p.yz = m * p.yz; p.y += y; n.yz = m * n.yz; }
void tilt(inout vec3 p, inout vec3 n, float a, vec2 at) { mat2 m = swing(a); p.xy -= at; p.xy = m * p.xy; p.xy += at; n.xy = m * n.xy; }
void turnTo(inout vec3 p, inout vec3 n, float a) { mat2 m = swing(a); p.xz = m * p.xz; n.xz = m * n.xz; }
// act: what they do, where in the movement they are, how fast, which hat.
void move(inout vec3 p, inout vec3 n) {
  float limb = part.y;
  float t = time * act.z + act.y;
  float left = limb < 1.5 || (limb > 2.5 && limb < 3.5) ? 1.0 : -1.0;
  bool leg = limb > 0.5 && limb < 2.5;
  bool arm = limb > 2.5 && limb < 4.5;
  float hip = HIP;
  if (act.x < 0.5) {
    if (leg) bend(p, n, sin(t) * 0.62 * left, hip);
    if (arm) bend(p, n, -sin(t) * 0.5 * left, 3.15);
    p.y += abs(cos(t)) * 0.14;
  } else if (act.x < 1.5) {
    // They take turns: now one talks with his hands, now he listens.
    float say = smoothstep(0.2, 0.7, sin(time * 0.7 + act.y));
    if (arm) bend(p, n, left > 0.0 ? -say * (1.1 + sin(t * 2.3) * 0.45) : -0.15 - say * 0.3, 3.15);
    if (limb > 4.5) turnTo(p, n, sin(time * 0.5 + act.y * 3.0) * 0.4);
    tilt(p, n, sin(time * 0.6 + act.y) * 0.035, vec2(0.0));
  } else if (act.x < 2.5) {
    // On the beat: down, up, arms like a wave, and round once in a while.
    float b = time * 6.2 + act.y;
    if (leg) tilt(p, n, (0.2 + 0.24 * abs(sin(b * 0.5))) * left, vec2(0.31 * left, hip));
    if (arm) tilt(p, n, left * (1.25 + 0.95 * sin(b * 0.5 + left * 0.8)), vec2(0.8 * left, 3.15));
    if (limb > 4.5) bend(p, n, sin(b) * 0.25, 3.3);
    if (!leg) p.y -= 0.16 + 0.18 * sin(b);
    p.x += sin(b * 0.5) * 0.35;
    float spin = smoothstep(0.62, 0.95, fract(time * 0.11 + act.y));
    turnTo(p, n, spin * 12.566 + sin(b * 0.25) * 0.5);
  } else {
    if (arm) bend(p, n, -0.12 - 0.1 * sin(time * 0.8 + act.y), 3.15);
    if (limb > 4.5) turnTo(p, n, sin(time * 0.35 + act.y * 5.0) * 0.6);
    p.y += limb > 2.5 || limb < 0.5 ? sin(time * 5.0 * act.z + act.y) * 0.05 * act.z : 0.0;
  }
  // Only the hat they wear.
  if (part.z > 0.5 && abs(part.z - act.w) > 0.5) p = vec3(0.0, 3.8, 0.0);
  vDye = part.x < 0.5 ? dyeA : part.x < 1.5 ? dyeB : part.x < 2.5 ? dyeC : part.x < 3.5 ? dyeD : part.x < 4.5 ? vec3(0.62) : mix(dyeA, vec3(0.9), act.w < 1.5 || act.w > 3.5 ? 0.75 : 0.0);
}`;

/** `shine` is how much of their colours shows without any light: in the evening they must still be read from above. */
function crowd({ scene, keep, clock, geo, people, hip, shine }) {
  const n = people.length;
  if (!n) return null;
  const mat = keep(new THREE.MeshLambertMaterial());
  mat.onBeforeCompile = (s) => {
    s.uniforms.time = clock;
    s.vertexShader = s.vertexShader
      .replace('#include <common>', `#include <common>\n${MOVES.replace('HIP', hip.toFixed(2))}`)
      .replace('#include <beginnormal_vertex>', 'vec3 objectNormal = normal; vec3 moved = position; move(moved, objectNormal);')
      .replace('#include <begin_vertex>', 'vec3 transformed = moved;');
    s.fragmentShader = s.fragmentShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vDye;')
      .replace('#include <color_fragment>', 'diffuseColor.rgb = vDye;')
      .replace('#include <emissivemap_fragment>', `totalEmissiveRadiance += diffuseColor.rgb * ${shine.toFixed(2)};`);
  };
  // The hip is written into the shader, so two crowds with other hips are two programs.
  mat.customProgramCacheKey = () => `folk${hip}${shine}`;
  const c = new THREE.Color();
  const own = keep(geo);
  for (const [name, read] of [['dyeA', (p) => p.coat], ['dyeB', (p) => p.pants], ['dyeC', (p) => p.skin], ['dyeD', (p) => p.hair]]) {
    own.setAttribute(name, new THREE.InstancedBufferAttribute(new Float32Array(people.flatMap((p) => c.set(read(p)).toArray())), 3));
  }
  own.setAttribute('act', new THREE.InstancedBufferAttribute(new Float32Array(people.flatMap((p) => [p.act, p.phase, p.speed, p.hat ?? 0])), 4));
  const mesh = keep(new THREE.InstancedMesh(own, mat, n));
  mesh.frustumCulled = false;
  scene.add(mesh);
  return mesh;
}

export function makePeople({ scene, keep, clock, rand, night, people }) {
  const one = (list) => list[Math.floor(rand() * list.length)];
  for (const p of people) {
    const hat = p.hat ?? 1 + Math.floor(rand() * 4);
    Object.assign(p, {
      hat, coat: p.coat ?? one(COATS), pants: one(PANTS), skin: one(SKINS),
      hair: hat === AFRO || hat === SHORT ? one(HAIR) : one(COATS),
    });
  }
  return crowd({ scene, keep, clock, geo: body(), people, hip: 1.75, shine: night ? 0.42 : 0.08 });
}

export function makeDogs({ scene, keep, clock, night, dogs }) {
  dogs.forEach((d, i) => Object.assign(d, { coat: [0xa9713a, 0xe9dcc2, 0x4a3626][i % 3], pants: 0, skin: 0, hair: 0x241a16 }));
  return crowd({ scene, keep, clock, geo: dog(), people: dogs, hip: 0.85, shine: night ? 0.4 : 0.08 });
}

/**
 * Pigeons peck on the pavement, go up all at once, make a round over the roofs and come back.
 * `flocks`: [{x, y, z, up: how high they fly, wide, phase}]. All of it is a function of the clock.
 */
export function makePigeons({ scene, keep, clock, rand, flocks, each = 12, night }) {
  if (!flocks.length) return;
  const tri = [];
  const wing = [];
  const add = (w, ...points) => { for (const p of points) { tri.push(...p); wing.push(w); } };
  // A body with a tail, and a wing on each side.
  for (const [a, b] of [[[0.3, 0.3, 0.1], [0, 0.62, 0.1]], [[0, 0.62, 0.1], [-0.3, 0.3, 0.1]], [[-0.3, 0.3, 0.1], [0, 0.05, 0.1]], [[0, 0.05, 0.1], [0.3, 0.3, 0.1]]]) {
    add(0, a, b, [0, 0.62, 0.95]);
    add(0, b, a, [0, 0.35, -1]);
  }
  for (const s of [1, -1]) {
    add(s, [0.1 * s, 0.5, 0.45], [0.1 * s, 0.5, -0.4], [1.3 * s, 0.5, -0.25]);
    add(s, [0.1 * s, 0.5, 0.45], [1.3 * s, 0.5, -0.25], [1.05 * s, 0.5, 0.3]);
  }
  const geo = keep(new THREE.InstancedBufferGeometry());
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(tri), 3));
  geo.setAttribute('wing', new THREE.BufferAttribute(new Float32Array(wing), 1));
  const birds = flocks.flatMap((f) => Array.from({ length: each }, () => {
    const [a, r] = [rand() * 6.28, Math.sqrt(rand()) * f.wide];
    return { f, x: f.x + Math.cos(a) * r, z: f.z + Math.sin(a) * r * 0.7, seed: rand() };
  }));
  geo.setAttribute('at', new THREE.InstancedBufferAttribute(new Float32Array(birds.flatMap((b) => [b.x, b.f.y, b.z, b.seed])), 4));
  geo.setAttribute('flock', new THREE.InstancedBufferAttribute(new Float32Array(birds.flatMap((b) => [b.f.x, b.f.z, b.f.up, b.f.phase])), 4));
  geo.instanceCount = birds.length;
  const mesh = new THREE.Mesh(geo, keep(new THREE.ShaderMaterial({
    side: THREE.DoubleSide, uniforms: { time: clock, tone: { value: new THREE.Color(night ? 0xaeb2cc : 0xd6dae6) } },
    vertexShader: `
      attribute vec4 at; attribute vec4 flock; attribute float wing;
      uniform float time; varying float light;
      float turnOf(float t) { return fract(t / 34.0 + flock.w - at.w * 0.018); }
      float high(float k) { return smoothstep(0.62, 0.72, k) * (1.0 - smoothstep(0.88, 0.99, k)); }
      vec3 way(float t) {
        float k = turnOf(t);
        float up = high(k);
        float a = (k - 0.62) * 34.0 * 1.15 + at.w * 1.1;
        vec3 ring = vec3(flock.x + cos(a) * (24.0 + at.w * 8.0), at.y + flock.z + sin(a * 1.7 + at.w * 9.0) * 2.5, flock.y - 10.0 + sin(a) * (17.0 + at.w * 7.0));
        vec3 p = mix(at.xyz, ring, up * up * (3.0 - 2.0 * up));
        p.y = mix(at.y, ring.y, up);
        return p;
      }
      void main() {
        float k = turnOf(time);
        float up = high(k);
        vec3 p = way(time);
        vec3 on = way(time + 0.06) - p;
        float idle = at.w * 40.0 + floor(time * 0.35 + at.w * 9.0) * 1.7;
        vec3 fore = up > 0.001 ? normalize(vec3(on.x, on.y * 0.5, on.z) + 0.0001) : vec3(sin(idle), 0.0, cos(idle));
        vec3 side = normalize(vec3(fore.z, 0.0, -fore.x));
        vec3 top = cross(fore, side);
        vec3 b = position * 0.95;
        float open = smoothstep(0.0, 0.05, up);
        if (wing != 0.0) {
          float flap = sin(time * 17.0 + at.w * 50.0) * 0.9 * open;
          float out_ = abs(b.x) * mix(0.25, 1.0, open);
          b.x = wing * out_ * cos(flap);
          b.y += out_ * sin(flap);
        } else b.y -= (1.0 - open) * max(0.0, b.z) * max(0.0, sin(time * 5.0 + at.w * 60.0)) * 0.6;
        light = wing != 0.0 ? 1.0 : 0.62;
        gl_Position = projectionMatrix * viewMatrix * vec4(p + side * b.x + top * b.y + fore * b.z, 1.0);
      }`,
    fragmentShader: 'uniform vec3 tone; varying float light; void main() { gl_FragColor = vec4(tone * light, 1.0);\n#include <colorspace_fragment>\n}',
  })));
  mesh.frustumCulled = false;
  scene.add(mesh);
}
