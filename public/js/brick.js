// The buildings of a city: photographs of fronts put together from an open kit of brick, stone and
// iron, wrapped around plain boxes. A whole city is one picture and one draw call.
// The pictures are made by tools/city; where they come from is written in public/city/SOURCES.md.
import * as THREE from 'three';
import KIT from '/js/citykit.js';
import TOWN from '/js/townkit.js';

/** Where the light of the pictures comes from; the shadows on the ground must agree with it. */
export const SUN = new THREE.Vector3(-0.485, 0.616, 0.621);
/** Units of the map for one metre of the kit. */
export const UNIT = 1.9;

/** The full address of a file, with its print, so the browser keeps it for good (see assets.rs). */
export const fileAt = (path) => { try { return import.meta.resolve(path); } catch { return path; } };
const UPRIGHT = { imageOrientation: 'flipY', premultiplyAlpha: 'none', colorSpaceConversion: 'none' };
/** Whether this browser turns a picture upside down when told to, as the graphics card wants it: older ones ignore it. */
const turns = (async () => {
  const [a, b] = [1, 2].map((h) => Object.assign(document.createElement('canvas'), { width: 1, height: h }).getContext('2d'));
  b.fillRect(0, 0, 1, 1);
  a.drawImage(await createImageBitmap(b.canvas, UPRIGHT), 0, 0);
  return a.getImageData(0, 0, 1, 1).data[3] === 0;
})().catch(() => false);
/** Puts the picture in `t`. It is unpacked aside where that can be done: these are big, and the first frame would wait. */
async function load(t, url) {
  if (await turns) {
    t.image = await createImageBitmap(await (await fetch(url)).blob(), UPRIGHT);
    t.flipY = false;
  } else {
    t.image = await new THREE.ImageLoader().loadAsync(url);
  }
  t.needsUpdate = true;
}
const sheets = new Map();
/** The pictures are shared by every city and stay for good. */
function picture(name, set) {
  if (!sheets.has(name)) {
    const t = new THREE.Texture();
    const ready = load(t, fileAt(`/city/${name}.webp`)).then(() => true, () => false);
    t.colorSpace = THREE.SRGBColorSpace;
    t.anisotropy = 8;
    set?.(t);
    sheets.set(name, { t, ready });
  }
  return sheets.get(name);
}
export const sheet = (night, town = false) => picture(`${town ? 'town-' : ''}${night ? 'dusk' : 'day'}`);
export const street = () => picture('street', (t) => { t.wrapS = t.wrapT = THREE.RepeatWrapping; });
export const pavement = () => picture('pavement');
/** Asked for as soon as the map is, so the streets are dressed by the time they are looked at. */
export const early = () => { sheet(true); sheet(true, true); street(); pavement(); };

/** The sheet a picture is on: the player's corners are on the first, the rest of the country on the second. */
const bookOf = (name) => (KIT.at[name] ? KIT : TOWN);
const uvOf = (name) => {
  const book = bookOf(name);
  const [x, y, w, h] = book.at[name];
  // Half a pixel in, or the neighbour on the sheet shows along the edge.
  return [(x + 0.5) / book.w, 1 - (y + h - 0.5) / book.h, (x + w - 0.5) / book.w, 1 - (y + 0.5) / book.h];
};
/** How wide and high a front is, in units of the map. */
export const sizeOf = (name) => bookOf(name).size[name].map((v) => v * UNIT);

const props = new Map();
/** A car, a lamp, a tree: position, normal and colour, standing on the ground. */
export function propGeometry(name) {
  if (!props.has(name)) {
    const { p, c, k } = KIT.props[name];
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(Float32Array.from(p, (v) => v / 50), 3));
    const colors = new Float32Array(p.length);
    const ink = k.map((h) => new THREE.Color(`#${h}`));
    c.forEach((at, i) => { for (let v = 0; v < 3; v++) ink[at].toArray(colors, i * 9 + v * 3); });
    geo.setAttribute('color', new THREE.BufferAttribute(colors, 3));
    geo.computeVertexNormals();
    props.set(name, geo);
  }
  return props.get(name);
}

const COATS = [0x8f2f2a, 0x33506b, 0xd9c79a, 0x3f5a3c, 0x2b2830, 0xc77f2f];
const SKINS = [0x8a5a3c, 0xe0ac86, 0x5f3d2a, 0xc98f68, 0xf0c8a4, 0x74492f];
export const PEOPLE = COATS.length;
/** Somebody on the pavement: legs, coat, head, hat or hair. About as tall as a car is wide. */
export function personGeometry(n) {
  const key = `person${n}`;
  if (!props.has(key)) {
    const parts = [
      [new THREE.BoxGeometry(0.75, 1.2, 0.5).translate(0, 0.6, 0), 0x2a2a33],
      [new THREE.BoxGeometry(1.15, 1.35, 0.7).translate(0, 1.8, 0), COATS[n]],
      [new THREE.IcosahedronGeometry(0.48, 0).translate(0, 2.9, 0.04), SKINS[n]],
      [new THREE.CylinderGeometry(0.36, 0.5, 0.34, 6).translate(0, 3.22, -0.04), n % 2 ? 0x1f1a18 : COATS[(n + 2) % PEOPLE]],
    ].map(([g, c]) => [g.index ? g.toNonIndexed() : g, new THREE.Color(c)]);
    const geo = new THREE.BufferGeometry();
    for (const name of ['position', 'normal']) geo.setAttribute(name, new THREE.BufferAttribute(new Float32Array(parts.flatMap(([g]) => [...g.attributes[name].array])), 3));
    geo.setAttribute('color', new THREE.BufferAttribute(new Float32Array(parts.flatMap(([g, c]) => Array.from({ length: g.attributes.position.count }, () => c.toArray()).flat())), 3));
    props.set(key, geo);
  }
  return props.get(key);
}

/** The colour each sign throws on what is around it. */
const GLOW = { s_pawn: 0xffb52e, s_barber: 0xff5a4a, s_cab: 0xffb52e, s_pier: 0x58b8a8, s_pops: 0xff5a40, s_suds: 0x48b8ff, s_police: 0x4a80ff };

const tone = new THREE.Color();
/** Gathers the walls of a city, then draws them all at once. */
export class Walls {
  constructor(night = false, kind = '') {
    this.night = night;
    /** '' for the first sheet, 'town' for the second, 'floor' for what lies on the ground and takes shadows. */
    this.kind = kind;
    this.p = []; this.t = []; this.c = [];
    /** Light on the ground and in the air: [x, y, z, width, depth, colour, strength, flat]. */
    this.lights = [];
    this.shine = new Shine(night);
  }

  /** Light spilling on the ground, or a halo in front of a sign when `up`. */
  light(x, y, z, w, d, color, strength = 0.5, up = false) {
    this.lights.push([x, y, z, w, d, color, strength, up]);
  }

  /** All that light in one draw call, added to what is under it. */
  glow(keep) {
    if (!this.lights.length) return null;
    const p = []; const t = []; const c = [];
    for (const [x, y, z, w, d, color, strength, up] of this.lights) {
      const at = (a, b) => (up ? [x + (a * w) / 2, y + (b * d) / 2, z] : [x + (a * w) / 2, y, z - (b * d) / 2]);
      tone.set(color).multiplyScalar(strength);
      for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]]) {
        p.push(...at(a, b)); t.push((a + 1) / 2, (b + 1) / 2); c.push(tone.r, tone.g, tone.b);
      }
    }
    const geo = keep(new THREE.BufferGeometry());
    for (const [name, list, size] of [['position', p, 3], ['uv', t, 2], ['color', c, 3]]) geo.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
    const cv = document.createElement('canvas');
    cv.width = cv.height = 64;
    const g = cv.getContext('2d');
    const r = g.createRadialGradient(32, 32, 0, 32, 32, 32);
    [[0, 1], [0.25, 0.62], [0.55, 0.2], [1, 0]].forEach(([k, a]) => r.addColorStop(k, `rgba(255,255,255,${a})`));
    g.fillStyle = r;
    g.fillRect(0, 0, 64, 64);
    const mesh = new THREE.Mesh(geo, keep(new THREE.MeshBasicMaterial({
      map: keep(new THREE.CanvasTexture(cv)), vertexColors: true, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, fog: false,
    })));
    mesh.renderOrder = 5;
    mesh.frustumCulled = false;
    return mesh;
  }

  /** Four corners from the bottom left, as the eye sees them; `part` is the piece of the picture shown. */
  quad(name, a, b, c, d, shade = 1, tint = 0xffffff, part = [0, 0, 1, 1]) {
    // A picture from the other sheet goes to a heap of its own: one draw call for each sheet.
    if (!this.kind && !KIT.at[name]) { this.heap('town').quad(name, a, b, c, d, shade, tint, part); return; }
    const [u0, v0, u1, v1] = uvOf(name);
    const u = (k) => u0 + (u1 - u0) * k;
    const v = (k) => v0 + (v1 - v0) * k;
    tone.set(tint).multiplyScalar(shade);
    const [x0, y0, x1, y1] = part;
    for (const [q, s, r] of [[a, x0, y0], [b, x1, y0], [c, x1, y1], [a, x0, y0], [c, x1, y1], [d, x0, y1]]) {
      this.p.push(q[0], q[1], q[2]);
      this.t.push(u(s), v(r));
      this.c.push(tone.r, tone.g, tone.b);
    }
  }

  /** A box standing on `y`: {front, side, back, top} are pictures, `tint` leans the walls to another colour. */
  box(w, h, d, x, y, z, { front, side = front, back = side, top = 'roof0', tint, cut, roof = 1, tar = 0xffffff } = {}) {
    const [l, r, n, f, u] = [x - w / 2, x + w / 2, z + d / 2, z - d / 2, y + h];
    // A blind wall is not stretched: only as much of it is shown as the house is deep.
    const part = side === 'side' ? [0, 0, Math.min(1, d / (12 * UNIT)), Math.min(1, h / (9 * UNIT))] : cut;
    const by = this.night ? 0.62 : 0.66;
    this.quad(front, [l, y, n], [r, y, n], [r, u, n], [l, u, n], 1, tint, cut);
    this.quad(side, [r, y, n], [r, y, f], [r, u, f], [r, u, n], by, tint, part);
    this.quad(side, [l, y, f], [l, y, n], [l, u, n], [l, u, f], 0.94, tint, part);
    this.quad(back, [r, y, f], [l, y, f], [l, u, f], [r, u, f], by, tint, part);
    this.quad(top, [l, u, n], [r, u, n], [r, u, f], [l, u, f], roof, top === front ? tint : tar);
  }

  /** A front at its own proportions, `w` wide. Returns how high it stands. */
  house(name, w, d, x, y, z, more = {}) {
    const [fw, fh] = bookOf(name).size[name];
    const h = more.h ?? (w * fh) / fw;
    // No two roofs have the same age: old tar, new gravel, silver paint.
    const age = Math.abs(Math.sin(x * 12.9 + z * 78.2)) * 3;
    const tar = [0xffffff, 0xffe8cc, 0xf0f4ff][Math.floor(age) % 3];
    this.box(w, h, d, x, y, z, { front: name, side: 'side', roof: this.night ? 0.9 + (age % 1) * 0.5 : 0.85 + (age % 1) * 0.4, tar, top: `roof${Math.floor(age * 7) % 4}`, ...more });
    return h;
  }

  /** Something flat facing the street. */
  panel(name, w, h, x, y, z, tint) {
    this.quad(name, [x - w / 2, y, z], [x + w / 2, y, z], [x + w / 2, y + h, z], [x - w / 2, y + h, z], 1, tint);
  }

  /** A signboard with a little thickness; it hangs in front of a wall. */
  sign(name, w, x, y, z, d = 0.8) {
    const [, , pw, ph] = KIT.at[name];
    const h = (w * ph) / pw;
    this.box(w, h, d, x, y, z, { front: name, side: 'm_white', top: 'm_white', tint: 0xffffff, roof: 0.5 });
    if (this.night) this.light(x, y + h / 2, z - d / 2 - 0.05, w * 1.6, h * 5, GLOW[name] ?? 0xffb060, 0.55, true);
    return h;
  }

  awning(name, w, out, drop, x, y, z) {
    const [l, r, n] = [x - w / 2, x + w / 2, z + out];
    this.quad(name, [l, y - drop, n], [r, y - drop, n], [r, y, z], [l, y, z]);
    for (const e of [l, r]) this.quad('m_white', [e, y - drop, z], [e, y - drop, n], [e, y - drop, n], [e, y, z], 0.5);
  }

  heap(kind) {
    this.more ??= {};
    return (this.more[kind] ??= new Walls(this.night, kind));
  }

  /** A picture lying on the ground, seen from the south and turned by quarters. */
  floor(name, w, d, x, y, z, tint = 0xffffff, quarters = 0) {
    const [a, b] = [w / 2, d / 2];
    const c = [[x - a, y, z + b], [x + a, y, z + b], [x + a, y, z - b], [x - a, y, z - b]];
    this.heap('floor').quad(name, ...[0, 1, 2, 3].map((i) => c[(i + quarters) % 4]), 1, tint);
  }

  /** Every heap as a mesh. */
  meshes(keep) {
    return [this, ...Object.values(this.more ?? {})].map((w) => {
      const mesh = w.mesh(keep);
      if (!mesh || w.kind !== 'floor') return mesh;
      // The ground is lit by the lamps of the scene, and shadows fall on it.
      const up = new Float32Array(mesh.geometry.attributes.position.array.length).map((_, i) => (i % 3 === 1 ? 1 : 0));
      mesh.geometry.setAttribute('normal', new THREE.BufferAttribute(up, 3));
      mesh.material = keep(new THREE.MeshLambertMaterial({ map: mesh.material.map, vertexColors: true, side: THREE.DoubleSide }));
      mesh.castShadow = false;
      mesh.receiveShadow = true;
      return mesh;
    });
  }

  mesh(keep) {
    if (!this.p.length) return null;
    const geo = keep(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(this.p), 3));
    geo.setAttribute('uv', new THREE.BufferAttribute(new Float32Array(this.t), 2));
    geo.setAttribute('color', new THREE.BufferAttribute(new Float32Array(this.c), 3));
    const { t, ready } = sheet(this.night, !!this.kind);
    const mesh = new THREE.Mesh(geo, keep(new THREE.MeshBasicMaterial({ map: t, vertexColors: true, side: THREE.DoubleSide })));
    mesh.castShadow = true;
    const shine = this.shine.meshes(keep);
    if (shine.length) mesh.add(...shine);
    // Black walls until the picture is there would look broken; no walls at all look unfinished.
    mesh.visible = false;
    ready.then((ok) => { mesh.visible = ok; });
    this.p = this.t = this.c = null;
    return mesh;
  }
}

/** What shines without lighting anything itself: bulbs, flames. Drawn as round sparks that face the eye. */
const SPARK = {
  vertexShader: `attribute vec3 tint; attribute vec2 way; attribute vec3 how; varying vec3 vTint; varying vec2 vWay; varying float vOn; uniform float t;
    void main() {
      vWay = way; vTint = tint;
      // how: size, kind (0 steady, 1 chasing, 2 flame), phase.
      float chase = 0.28 + 0.9 * step(fract(how.z - t * 1.3), 0.45);
      float flame = 0.82 + 0.12 * sin(t * 9.0 + how.z) + 0.1 * sin(t * 23.0 + how.z * 3.0);
      vOn = how.y < 0.5 ? 1.0 : how.y < 1.5 ? chase : flame;
      vec4 at = modelViewMatrix * vec4(position, 1.0);
      at.xy += way * how.x * (how.y > 1.5 ? 0.9 + 0.1 * flame : 1.0);
      gl_Position = projectionMatrix * at;
    }`,
  fragmentShader: `varying vec3 vTint; varying vec2 vWay; varying float vOn;
    void main() {
      float r = length(vWay);
      if (r > 1.0) discard;
      float a = (1.0 - smoothstep(0.24, 0.4, r)) + 0.38 * (1.0 - r) * (1.0 - r);
      gl_FragColor = vec4(vTint * vOn * a, 1.0);
      #include <colorspace_fragment>
    }`,
};
const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
const clock = (uniforms) => () => { uniforms.t.value = still ? 0 : (performance.now() / 1000) % 600; };

/** The lights of a city that are more than a painted wall: neon tubes, their reflections, bulbs. */
export class Shine {
  constructor(night) {
    this.night = night;
    this.p = []; this.t = []; this.c = [];
    this.sparks = [];
    this.more = [];
  }

  quad(name, pts, [u0, v0, u1, v1], low, high = low) {
    const [a0, b0, a1, b1] = uvOf(name);
    const at = (u, v) => [a0 + (a1 - a0) * u, b0 + (b1 - b0) * v];
    const uv = [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)];
    for (const i of [0, 1, 2, 0, 2, 3]) {
      const s = i < 2 ? low : high;
      this.p.push(...pts[i]); this.t.push(...uv[i]); this.c.push(s, s, s);
    }
  }

  /** Tubes standing in the air, `w` wide. Returns how high they are. */
  neon(name, w, x, y, z, power = 1) {
    const [, , pw, ph] = KIT.at[name];
    const h = (w * ph) / pw;
    const [l, r] = [x - w / 2, x + w / 2];
    this.quad(name, [[l, y, z], [r, y, z], [r, y + h, z], [l, y + h, z]], [0, 0, 1, 1], power);
    return h;
  }

  /** A front seen again in the wet pavement before it: broken into bands, gone after `far` units. */
  mirror(name, w, x, y, z, far, power = 0.4, from = 0) {
    if (!this.night) return;
    const h = (w * KIT.at[name][3]) / KIT.at[name][2];
    const bands = 7;
    for (let i = 0; i < bands; i++) {
      const [a, b] = [i / bands, (i + 0.82) / bands];
      const v = (k) => Math.min(1, from + (k * far * 0.62) / h);
      const s = (k) => power * (1 - k) ** 1.3 * (i % 2 ? 0.7 : 1);
      const push = i % 2 ? 0.18 : -0.1;
      const [l, r] = [x - w / 2 + push, x + w / 2 + push];
      this.quad(name, [[l, y, z + a * far], [r, y, z + a * far], [r, y, z + b * far], [l, y, z + b * far]], [0, v(a), 1, v(b)], s(a), s(b));
    }
  }

  /** `kind`: 0 a steady bulb, 1 one of a chasing row, 2 a flame. */
  spark(x, y, z, size, color, kind = 0, phase = 0) {
    this.sparks.push([x, y, z, size, color, kind, phase]);
  }

  /** The pole of a barber, turning for as long as somebody watches. */
  pole(r, h, x, y, z) {
    this.more.push([r, h, x, y, z]);
  }

  meshes(keep) {
    const out = [];
    const geometry = (lists) => {
      const geo = keep(new THREE.BufferGeometry());
      for (const [name, list, size] of lists) geo.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
      return geo;
    };
    if (this.p.length) {
      const mesh = new THREE.Mesh(geometry([['position', this.p, 3], ['uv', this.t, 2], ['color', this.c, 3]]), keep(new THREE.MeshBasicMaterial({
        map: sheet(this.night).t, vertexColors: true, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide, fog: false,
      })));
      mesh.renderOrder = 6;
      out.push(mesh);
    }
    if (this.sparks.length) {
      const [p, c, w, k] = [[], [], [], []];
      for (const [x, y, z, size, color, kind, phase] of this.sparks) {
        tone.set(color);
        for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]]) {
          p.push(x, y, z); c.push(tone.r, tone.g, tone.b); w.push(a, b); k.push(size, kind, phase);
        }
      }
      const uniforms = { t: { value: 0 } };
      const mesh = new THREE.Mesh(geometry([['position', p, 3], ['tint', c, 3], ['way', w, 2], ['how', k, 3]]), keep(new THREE.ShaderMaterial({
        ...SPARK, uniforms, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
      })));
      mesh.onBeforeRender = clock(uniforms);
      mesh.renderOrder = 7;
      out.push(mesh);
    }
    for (const [r, h, x, y, z] of this.more) {
      const uniforms = { t: { value: 0 } };
      const mesh = new THREE.Mesh(keep(new THREE.CylinderGeometry(r, r, h, 20, 1, true)), keep(new THREE.ShaderMaterial({
        uniforms,
        vertexShader: 'varying vec2 vUv; varying vec3 vN; void main() { vUv = uv; vN = normalize(normalMatrix * normal); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }',
        fragmentShader: `varying vec2 vUv; varying vec3 vN; uniform float t;
          void main() {
            float s = fract(vUv.x + vUv.y * ${(h / 8).toFixed(2)} - t * 0.35) * 4.0;
            vec3 c = s < 1.1 ? vec3(0.86, 0.02, 0.02) : s < 2.0 ? vec3(1.0, 0.93, 0.85) : s < 3.1 ? vec3(0.03, 0.12, 0.7) : vec3(1.0, 0.93, 0.85);
            gl_FragColor = vec4(c * (0.45 + 0.65 * max(0.0, vN.z)), 1.0);
            #include <colorspace_fragment>
          }`,
      })));
      mesh.onBeforeRender = clock(uniforms);
      mesh.position.set(x, y + h / 2, z);
      out.push(mesh);
    }
    for (const m of out) m.frustumCulled = false;
    this.p = this.t = this.c = this.sparks = null;
    return out;
  }
}
