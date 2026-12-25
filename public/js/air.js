// Light and air: pools under the lamps, headlights, neon on wet ground, steam, haze.
// Nothing here is a real light. Every glow is a flat square with a soft shape drawn on it, and all of
// them together are two or three draw calls.
import * as THREE from 'three';

/** The shapes of light: lying on the ground, thrown ahead of a car, hanging in the air, mirrored in the wet ground, falling from a lamp. */
export const [POOL, CONE, HALO, WET, SHAFT] = [0, 1, 2, 3, 4];
/** What a light does with time: a tube that buzzes, and the two halves of a police lamp. */
export const buzz = (seed) => 0.05 + (seed % 1) * 0.9;
export const [BEAT_RED, BEAT_BLUE] = [1.5, 2.5];

let noise;
/** Clouds in the red and the green of a small picture that repeats: puddles, ripples and steam are cut out of it. */
export function clouds() {
  if (noise) return noise;
  const N = 128;
  const out = new Uint8Array(N * N * 4);
  let s = 77;
  const roll = () => { s = (s * 16807) % 2147483647; return s / 2147483647; };
  for (let ch = 0; ch < 2; ch++) {
    const sum = new Float32Array(N * N);
    let total = 0;
    for (let cells = 4, weight = 1; cells <= 32; cells *= 2, weight *= 0.55) {
      const grid = Array.from({ length: cells * cells }, roll);
      total += weight;
      for (let y = 0; y < N; y++) {
        for (let x = 0; x < N; x++) {
          const [gx, gy] = [(x * cells) / N, (y * cells) / N];
          const [ix, iy] = [Math.floor(gx), Math.floor(gy)];
          const [fx, fy] = [gx - ix, gy - iy].map((v) => v * v * (3 - 2 * v));
          const at = (a, b) => grid[((iy + b) % cells) * cells + ((ix + a) % cells)];
          sum[y * N + x] += weight * ((at(0, 0) * (1 - fx) + at(1, 0) * fx) * (1 - fy) + (at(0, 1) * (1 - fx) + at(1, 1) * fx) * fy);
        }
      }
    }
    for (let i = 0; i < N * N; i++) out[i * 4 + ch] = Math.min(255, (sum[i] / total) * 255);
  }
  noise = new THREE.DataTexture(out, N, N);
  noise.wrapS = noise.wrapT = THREE.RepeatWrapping;
  noise.magFilter = THREE.LinearFilter;
  noise.minFilter = THREE.LinearMipmapLinearFilter;
  noise.generateMipmaps = true;
  noise.needsUpdate = true;
  return noise;
}

const VERTEX = `
attribute vec4 at; attribute vec4 shape; attribute vec4 ink;
uniform float time; uniform float floorY; uniform vec2 far; uniform float mode;
varying vec2 q; varying vec3 tone; varying vec2 spot; varying float kind; varying float fade; varying float haze;
float roll(float n) { return fract(sin(n * 91.7) * 4375.5); }
float pulse(float f) {
  if (f <= 0.0) return 1.0;
  if (f < 1.0) {
    // A tube holds for a while, then stammers for a second.
    float t = time * 0.22 + f * 37.0;
    float bad = step(roll(floor(t) + f * 13.0), 0.3) * step(fract(t), 0.22);
    return 1.0 - bad * 0.8 * step(0.35, roll(floor(time * 13.0) + f * 7.0));
  }
  float beat = fract(time * 1.5);
  float mine = f < 2.0 ? beat : fract(beat + 0.5);
  return smoothstep(0.0, 0.06, mine) * smoothstep(0.5, 0.38, mine);
}
void main() {
  q = position.xy * 2.0;
  kind = shape.z;
  haze = shape.w;
  vec2 size = shape.xy * 0.5;
  vec3 fore = vec3(sin(at.w), 0.0, cos(at.w));
  vec3 side = vec3(fore.z, 0.0, -fore.x);
  vec3 p = at.xyz;
  bool lying = kind < 1.5;
  if (kind < 0.5) p += side * q.x * size.x + fore * q.y * size.y;
  else if (kind < 1.5) p += side * q.x * size.x + fore * (q.y + 1.0) * size.y;
  else if (kind > 2.5 && kind < 3.5) {
    // Where the eye finds this light in the wet ground: the light upside down, seen through the surface.
    float up = at.y - floorY;
    vec3 under = vec3(at.x, floorY - up, at.z);
    p = mix(under, cameraPosition, up / (cameraPosition.y - floorY + up));
    vec3 back = cameraPosition - p;
    float low = length(back.xz) / length(back);
    vec3 way = vec3(normalize(back.xz + vec2(0.0, 0.001)), 0.0).xzy;
    p += way * q.y * size.y * low + vec3(way.z, 0.0, -way.x) * q.x * size.x;
  } else if (kind > 3.5) {
    vec3 wide = normalize(vec3(cameraPosition.z - at.z, 0.0, at.x - cameraPosition.x));
    p += wide * q.x * size.x + vec3(0.0, (q.y - 1.0) * size.y, 0.0);
  }
  spot = p.xz;
  vec4 eye = viewMatrix * vec4(p, 1.0);
  // A halo stands a little in front of its lamp, so the lamp does not cut it in two.
  if (kind > 1.5 && kind < 2.5) { eye.xy += q * size; eye.z += 1.2; }
  fade = 1.0 - smoothstep(far.x, far.y, -eye.z);
  tone = ink.rgb * pulse(ink.a);
  gl_Position = projectionMatrix * eye;
  if (mode > 0.5 && mode < 1.5 && !lying) gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
}`;

const SHAPES = `
uniform sampler2D noise; uniform float mode;
varying vec2 q; varying vec3 tone; varying vec2 spot; varying float kind; varying float fade; varying float haze;
// Dark ground shows steps in a long soft edge; a grain of half a step hides them.
float grain() { return (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - 0.5) / 255.0; }
float body() {
  float r = length(q);
  if (kind < 0.5) { float k = max(0.0, 1.0 - r * r); return k * k; }
  if (kind < 1.5) {
    float v = (q.y + 1.0) * 0.5;
    float x = abs(q.x) / mix(0.2, 1.0, v);
    return (1.0 - smoothstep(0.25, 1.0, x)) * pow(1.0 - v, 1.4) * smoothstep(0.0, 0.05, v);
  }
  if (kind < 2.5) { float k = max(0.0, 1.0 - r); return mix(k * k * k + smoothstep(0.2, 0.05, r) * 0.7, k * k * 0.6, haze); }
  if (kind < 3.5) {
    vec2 n = texture2D(noise, spot * 0.021).rg;
    float wave = texture2D(noise, spot * vec2(0.05, 0.16)).g - 0.5;
    float x = q.x + wave * 0.9;
    float wet = mix(0.3, 1.0, smoothstep(0.4, 0.56, n.r));
    return exp(-x * x * 5.0) * pow(1.0 - abs(q.y), 1.3) * (1.0 - smoothstep(0.7, 1.0, abs(q.x))) * wet;
  }
  float v = (1.0 - q.y) * 0.5;
  float x = abs(q.x) / mix(0.08, 1.0, v);
  return (1.0 - smoothstep(0.0, 1.0, x)) * pow(1.0 - v, 1.5);
}`;

const LIGHT = `${SHAPES}
void main() {
  float a = body() * fade;
  gl_FragColor = vec4(tone * a * (mode > 0.5 ? 2.2 : 0.42 + 0.58 * step(1.5, kind)) + grain() * step(0.004, a), 1.0);
}`;
const SHADE = `${SHAPES}
void main() {
  vec2 p = q * q;
  float k = max(0.0, 1.0 - (kind > 0.5 ? p.x * p.x + p.y * p.y : p.x + p.y));
  gl_FragColor = vec4(0.02, 0.01, 0.05, k * tone.r * fade);
}`;

const ink = new THREE.Color();
/** Many soft shapes, one buffer. Those that move are told where they are with `move`. */
export class Glows {
  constructor() { this.at = []; this.shape = []; this.ink = []; }

  get count() { return this.at.length / 4; }

  /** `soft`: a halo without a lamp in its middle. Lights are mixed as the eye sees them on the screen, so their colours are used as written. */
  add(kind, x, y, z, w, l, color, strength, { turn = 0, flick = 0, soft = 0 } = {}) {
    ink.setHex(color, THREE.LinearSRGBColorSpace).multiplyScalar(strength);
    this.at.push(x, y, z, turn);
    this.shape.push(w, l, kind, soft);
    this.ink.push(ink.r, ink.g, ink.b, flick);
    return this.count - 1;
  }

  move(i, x, y, z, turn = 0) {
    const a = this.live.at.array;
    a[i * 4] = x; a[i * 4 + 1] = y; a[i * 4 + 2] = z; a[i * 4 + 3] = turn;
  }

  /** The same colour, stronger or weaker than it was given. */
  dim(i, k) {
    for (let c = 0; c < 3; c++) this.live.ink.array[i * 4 + c] = this.ink[i * 4 + c] * k;
  }

  geometry(keep) {
    const geo = keep(new THREE.InstancedBufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0]), 3));
    geo.setIndex([0, 1, 2, 0, 2, 3]);
    this.live = {};
    for (const name of ['at', 'shape', 'ink']) {
      this.live[name] = new THREE.InstancedBufferAttribute(new Float32Array(this[name]), 4);
      geo.setAttribute(name, this.live[name]);
    }
    geo.instanceCount = this.count;
    return geo;
  }

  touch() { this.live.at.needsUpdate = this.live.ink.needsUpdate = true; }
}

/** The shared parts of the air of one city: its clock, how far one sees, and how each kind of thing is mixed in. */
export function makeAir({ scene, keep, floorY }) {
  const fog = scene.fog;
  const uniforms = { time: { value: 0 }, floorY: { value: floorY }, noise: { value: clouds() }, far: { value: new THREE.Vector2(fog?.near ?? 1e5, fog?.far ?? 2e5) } };
  const material = (fragmentShader, mode, more) => keep(new THREE.ShaderMaterial({
    vertexShader: VERTEX, fragmentShader, transparent: true, depthWrite: false, side: THREE.DoubleSide,
    polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -4,
    uniforms: { ...uniforms, mode: { value: mode } }, ...more,
  }));
  const add = material(LIGHT, 0, { blending: THREE.AdditiveBlending });
  // Light that falls on something shows it: this one brightens the ground it lies on instead of hiding it.
  const lift = material(LIGHT, 1, { blending: THREE.CustomBlending, blendSrc: THREE.DstColorFactor, blendDst: THREE.OneFactor });
  const shade = material(SHADE, 2);
  const mount = (geo, mat, order) => {
    const mesh = new THREE.Mesh(geo, mat);
    mesh.frustumCulled = false;
    mesh.renderOrder = order;
    scene.add(mesh);
    return mesh;
  };
  return {
    uniforms,
    mount,
    /** `over` is for what shines through the mist, which is drawn late. */
    lights(glows, over = 0) {
      if (!glows.count) return;
      const geo = glows.geometry(keep);
      mount(geo, lift, 4 + over);
      mount(geo, add, 5 + over);
    },
    shades(glows) { if (glows.count) mount(glows.geometry(keep), shade, 2); },
  };
}

/** Rain fell an hour ago: a film over the streets with the evening sky in its puddles, deepest along the kerbs. */
export function wetGround({ air, keep, size, half, pitch, street, high, low }) {
  const mat = keep(new THREE.ShaderMaterial({
    transparent: true, depthWrite: false,
    blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor,
    polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2,
    uniforms: { ...air.uniforms, high: { value: new THREE.Color(high) }, low: { value: new THREE.Color(low) }, grid: { value: new THREE.Vector3(half + street / 2, pitch, street / 2) } },
    vertexShader: `varying vec3 p; void main() { p = (modelMatrix * vec4(position, 1.0)).xyz; gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.0); }`,
    fragmentShader: `
      uniform sampler2D noise; uniform vec3 high; uniform vec3 low; uniform vec3 grid; uniform vec2 far; varying vec3 p;
      void main() {
        float a = texture2D(noise, p.xz * 0.013).r;
        float b = texture2D(noise, p.xz * 0.047 + 0.3).g;
        vec2 off = abs(mod(p.xz + grid.x + grid.y * 0.5, grid.y) - grid.y * 0.5);
        float gutter = smoothstep(2.6, 0.0, abs(min(off.x, off.y) - grid.z + 0.8));
        float pool = smoothstep(0.53, 0.62, a * 0.72 + b * 0.28 + gutter * 0.07);
        vec3 eye = p - cameraPosition;
        float flatness = 1.0 - abs(eye.y) / length(eye);
        float shine = 0.25 + 0.9 * flatness;
        vec3 sky = mix(high, low, clamp(flatness * 1.5 + (b - 0.5) * 0.5, 0.0, 1.0));
        float fade = 1.0 - smoothstep(far.x, far.y, length(eye));
        gl_FragColor = vec4(sky * shine * (0.04 + 0.96 * pool) * fade, (0.22 + 0.4 * pool) * fade);
        #include <colorspace_fragment>
      }`,
  }));
  const mesh = air.mount(keep(new THREE.PlaneGeometry(size, size).rotateX(-Math.PI / 2)), mat, 1);
  mesh.position.y = 0.07;
}

/**
 * Steam and haze, one draw call. `puffs`: [{x, y, z, rise, from, to: how wide it starts and ends,
 * every: seconds it lives, seed, alpha, color, lean}].
 */
export function makeSteam({ air, keep, puffs }) {
  if (!puffs.length) return;
  const geo = keep(new THREE.InstancedBufferGeometry());
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0]), 3));
  geo.setIndex([0, 1, 2, 0, 2, 3]);
  const put = (name, size, read) => geo.setAttribute(name, new THREE.InstancedBufferAttribute(new Float32Array(puffs.flatMap(read)), size));
  put('at', 4, (p) => [p.x, p.y, p.z, p.seed]);
  put('way', 4, (p) => [p.rise, p.from, p.to, p.every]);
  put('ink', 4, (p) => [...ink.setHex(p.color, THREE.LinearSRGBColorSpace).toArray(), p.alpha]);
  put('lean', 1, (p) => [p.lean ?? 5]);
  geo.instanceCount = puffs.length;
  air.mount(geo, keep(new THREE.ShaderMaterial({
    transparent: true, depthWrite: false, uniforms: air.uniforms,
    vertexShader: `
      attribute vec4 at; attribute vec4 way; attribute vec4 ink; attribute float lean;
      uniform float time; uniform vec2 far; varying vec2 q; varying vec4 tone; varying vec2 cut;
      void main() {
        float t = fract(time / way.w + at.w);
        q = position.xy * 2.0;
        vec3 p = at.xyz + vec3(lean * t * t + sin(t * 5.0 + at.w * 40.0) * lean * 0.12, way.x * t, sin(at.w * 90.0) * lean * 0.3 * t);
        float size = mix(way.y, way.z, sqrt(t));
        vec4 eye = viewMatrix * vec4(p, 1.0);
        eye.xy += position.xy * size;
        eye.z += size * 0.3;
        cut = position.xy * 0.24 + vec2(at.w * 7.0, at.w * 3.0 - t * 0.1);
        tone = vec4(ink.rgb, ink.a * smoothstep(0.0, 0.15, t) * (1.0 - smoothstep(0.35, 1.0, t)) * (1.0 - smoothstep(far.x, far.y, -eye.z)));
        gl_Position = projectionMatrix * eye;
      }`,
    fragmentShader: `
      uniform sampler2D noise; varying vec2 q; varying vec4 tone; varying vec2 cut;
      void main() {
        float k = max(0.0, 1.0 - dot(q, q));
        gl_FragColor = vec4(tone.rgb, tone.a * k * (0.25 + 0.75 * smoothstep(0.25, 0.7, texture2D(noise, cut).r + k * 0.15)));
      }`,
  })), 6);
}

/** The print of the whole picture: a little more light in the middle, cooler and darker towards the edges. */
export function makeGrade({ air, keep, middle, edge }) {
  const geo = keep(new THREE.BufferGeometry());
  geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  air.mount(geo, keep(new THREE.ShaderMaterial({
    transparent: true, depthTest: false, depthWrite: false,
    // Twice what is there times this: half of one leaves the picture as it is.
    blending: THREE.CustomBlending, blendSrc: THREE.DstColorFactor, blendDst: THREE.SrcColorFactor,
    uniforms: { middle: { value: new THREE.Vector3(...middle) }, edge: { value: new THREE.Vector3(...edge) } },
    vertexShader: 'varying vec2 q; void main() { q = position.xy; gl_Position = vec4(position.xy, 0.0, 1.0); }',
    fragmentShader: `uniform vec3 middle; uniform vec3 edge; varying vec2 q;
      void main() { gl_FragColor = vec4(mix(middle, edge, smoothstep(0.35, 1.5, length(q * vec2(1.0, 0.95)))) * 0.5, 1.0); }`,
  })), 25);
}
