import * as THREE from 'three';
import { SVGLoader } from 'three/addons/loaders/SVGLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { LineSegments2 } from 'three/addons/lines/LineSegments2.js';
import { LineSegmentsGeometry } from 'three/addons/lines/LineSegmentsGeometry.js';
import { LineMaterial } from 'three/addons/lines/LineMaterial.js';
import { makeTurf, MAP_W, MAP_H } from '/js/turf.js';
import { buildCity } from '/js/dive.js';
import { buildAtlas } from '/js/atlas.js';
import { fileAt } from '/js/brick.js';
import { makeHome } from '/js/home.js';
import { makePlacer, mapType } from '/js/labels.js';

const PAPER = 0xf6f1e3;
const RED = 0xe0261d;
const GOLD = 0xe8b330;
const CX = 487.5;
const CZ = 305;
const HOME = { pos: new THREE.Vector3(0, 760, 700), target: new THREE.Vector3(0, 0, 40) };
const UP = new THREE.Vector3(0, 1, 0);

const BG = 0x0b0907;
const MUTED = '#8c8372';
const MODES = ['control', 'pressure', 'money'];
const EDGE = 0x14110e;
// States lie almost flat, like a political map on a desk; the relief is painted into them.
const FLAT = 2.5;
// Counters are wider than tall, like the pieces of a war game.
const COUNTER = 1;
// However far the eye is, a counter that shows is between these heights on screen, in pixels.
const COUNTER_PX = [30, 74];

// One map for the whole world. America's board (us-atlas pixels, Albers USA) is put back on the
// globe: a board point goes to its longitude and latitude, then to an equirectangular world whose
// parallels are true at 38.7°N and whose scale is the board's, so America keeps its size and shape
// and the rest of the world lies around it.
const DEG = Math.PI / 180;
const LON0 = -96.6;
const LAT0 = 38.7;
const K = 1300 * DEG;
const KX = K * Math.cos(LAT0 * DEG);
const PROJ = { lon0: LON0, lat0: LAT0, k: K, kx: KX };
const project = (lon, lat) => [(lon - LON0) * KX, -(lat - LAT0) * K];
// Past this camera distance the map shows the world rather than the board.
const WORLD_AT = 2800;

/** The inverse of one of d3's conic equal-area projections, as us-atlas used them. */
function conicInvert(p0, p1, rot, cLon, cLat, k, tx, ty) {
  const s0 = Math.sin(p0 * DEG);
  const n = (s0 + Math.sin(p1 * DEG)) / 2;
  const c = 1 + s0 * (2 * n - s0);
  const r0 = Math.sqrt(c) / n;
  const r = Math.sqrt(c - 2 * n * Math.sin(cLat * DEG)) / n;
  const cx = r * Math.sin(cLon * DEG * n);
  const cy = r0 - r * Math.cos(cLon * DEG * n);
  return (x, y) => {
    const px = (x - tx) / k + cx;
    const py = -(y - ty) / k + cy;
    const r0y = r0 - py;
    let l = Math.atan2(px, Math.abs(r0y)) * Math.sign(r0y);
    if (r0y * n < 0) l -= Math.PI * Math.sign(px) * Math.sign(r0y);
    const phi = Math.asin(Math.max(-1, Math.min(1, (c - (px * px + r0y * r0y) * n * n) / (2 * n))));
    return [l / n / DEG - rot, phi / DEG];
  };
}
// d3.geoAlbersUsa().scale(1300).translate([487.5, 305]): the lower 48 and the two insets.
const LOWER48 = conicInvert(29.5, 45.5, 96, -0.6, 38.7, 1300, 487.5, 305);
const ALASKA = conicInvert(55, 65, 154, -2, 58.5, 1300 * 0.35, 487.5 - 0.307 * 1300, 305 + 0.201 * 1300);
const HAWAII = conicInvert(8, 18, 157, -3, 19.9, 1300, 487.5 - 0.205 * 1300, 305 + 0.212 * 1300);

/** A board point to its place on the world map, in scene coordinates. */
function boardToWorld(bx, by, abbr) {
  const inv = abbr === 'AK' ? ALASKA : abbr === 'HI' ? HAWAII : LOWER48;
  const [lon, lat] = inv(bx, by);
  return project(lon, lat);
}

let m = null;
let ringGeo = null;
let dashTex = null;
let glowTex = null;

const reduced = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;
const easeOut = (t) => (t >= 1 ? 1 : 1 - Math.pow(2, -10 * t));

function canvasTexture(w, h, draw) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  draw(c.getContext('2d'), w, h);
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  return t;
}

function glowTexture() {
  glowTex ??= canvasTexture(64, 64, (g, w) => {
    const r = g.createRadialGradient(w / 2, w / 2, 0, w / 2, w / 2, w / 2);
    r.addColorStop(0, 'rgba(255,255,255,1)');
    r.addColorStop(0.25, 'rgba(255,255,255,0.55)');
    r.addColorStop(1, 'rgba(255,255,255,0)');
    g.fillStyle = r;
    g.fillRect(0, 0, w, w);
  });
  return glowTex;
}

function turfTexture(canvas) {
  const t = new THREE.CanvasTexture(canvas);
  t.colorSpace = THREE.SRGBColorSpace;
  t.flipY = false;
  t.repeat.set(1 / MAP_W, 1 / MAP_H);
  t.anisotropy = 8;
  return t;
}

const TURF_GLSL = `
#ifdef USE_MAP
  vec2 svg = vMapUv * vec2(${MAP_W.toFixed(1)}, ${MAP_H.toFixed(1)});
  float d = distance(svg, uCenter) + sin(svg.x * 0.21) * 3.0 + sin(svg.y * 0.17 + svg.x * 0.05) * 3.0;
  float behind = smoothstep(uRadius - 4.0, uRadius, d);
  vec4 fresh = texture2D(map, vMapUv);
  vec4 stale = texture2D(uOld, vMapUv);
  vec4 turf = mix(fresh, stale, behind);
  float grey = dot(turf.rgb, vec3(0.299, 0.587, 0.114));
  // Printed ink on paper rather than bright paint.
  turf.rgb = mix(vec3(grey), turf.rgb, 0.8) * vec3(0.97, 0.93, 0.86);
  turf.rgb = mix(turf.rgb, vec3(0.93, 0.89, 0.8) * (0.5 + grey * 0.4), uMute);
  float rim = smoothstep(uRadius - 22.0, uRadius - 2.0, d) * (1.0 - behind) * step(0.04, distance(fresh.rgb, stale.rgb));
  diffuseColor *= turf;
  totalEmissiveRadiance += vec3(0.95, 0.12, 0.08) * rim * 1.8;
#endif`;

/** One material for every state top: the turf texture, with ink spreading from uCenter. */
function topMaterial(tex) {
  return posed(new THREE.MeshStandardMaterial({ map: tex, roughness: 0.55 }), 'top', (sh) => {
    Object.assign(sh.uniforms, m.turfUniforms);
    sh.fragmentShader = sh.fragmentShader
      .replace('#include <common>', '#include <common>\nuniform sampler2D uOld;\nuniform vec2 uCenter;\nuniform float uRadius;\nuniform float uMute;')
      .replace('#include <map_fragment>', TURF_GLSL);
  });
}

// The fifty states are drawn as one: every vertex knows its state, and each state's height, lift
// and ink are read from a small table. Moving one state costs nothing more than drawing them all.
const POSES = 64;
const POSED = `attribute float aState;\nuniform vec2 uPose[${POSES}];`;

function posed(mat, key, extra) {
  mat.onBeforeCompile = (sh) => {
    sh.uniforms.uPose = m.poses;
    sh.vertexShader = sh.vertexShader
      .replace('#include <common>', `#include <common>\n${POSED}`)
      .replace('#include <begin_vertex>', '#include <begin_vertex>\n  transformed.y = transformed.y * uPose[int(aState + 0.5)].x + uPose[int(aState + 0.5)].y;');
    extra?.(sh);
  };
  mat.customProgramCacheKey = () => 'posed-' + key;
  return mat;
}

/** The states' edges, each in its gang's darkened ink. */
function edgeMaterial() {
  return posed(new THREE.MeshLambertMaterial(), 'side', (sh) => {
    sh.uniforms.uInk = m.inks;
    sh.vertexShader = sh.vertexShader
      .replace('#include <common>', `#include <common>\nuniform vec3 uInk[${POSES}];\nvarying vec3 vInk;`)
      .replace('#include <begin_vertex>', '#include <begin_vertex>\n  vInk = uInk[int(aState + 0.5)];');
    sh.fragmentShader = sh.fragmentShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vInk;')
      .replace('#include <color_fragment>', 'diffuseColor.rgb *= vInk;');
  });
}

const HIDDEN = new THREE.MeshBasicMaterial({ visible: false });

/** One mesh of every state's tops and one of their sides, from the states' own geometries. */
function mergeBoard(geos) {
  const parts = [[], []];
  geos.forEach((geo, k) => {
    for (const gr of geo.groups) parts[gr.materialIndex].push([geo, gr, k]);
  });
  const [caps, sides] = parts.map((list) => {
    const n = list.reduce((a, [, gr]) => a + gr.count, 0);
    const out = { position: new Float32Array(n * 3), normal: new Float32Array(n * 3), uv: new Float32Array(n * 2), aState: new Float32Array(n) };
    let at = 0;
    for (const [geo, gr, k] of list) {
      for (const [name, size] of [['position', 3], ['normal', 3], ['uv', 2]]) {
        out[name].set(geo.attributes[name].array.subarray(gr.start * size, (gr.start + gr.count) * size), at * size);
      }
      out.aState.fill(k, at, at + gr.count);
      at += gr.count;
    }
    const g = new THREE.BufferGeometry();
    for (const [name, size] of [['position', 3], ['normal', 3], ['uv', 2], ['aState', 1]]) {
      g.setAttribute(name, new THREE.BufferAttribute(out[name], size));
    }
    return g;
  });
  const depth = posed(new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking }), 'depth');
  for (const [geo, mat] of [[caps, m.top], [sides, edgeMaterial()]]) {
    const mesh = new THREE.Mesh(geo, mat);
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.customDepthMaterial = depth;
    mesh.frustumCulled = false;
    m.scene.add(mesh);
  }
}

/** A state's side takes its gang's ink. */
function inkState(st, ink) {
  m.inks.value[st.k].set(ink).multiplyScalar(0.5);
}

function lineMaterial(opts) {
  const mat = new LineMaterial(opts);
  mat.resolution.copy(m.size);
  m.lineMats.push(mat);
  return mat;
}

/** A counter: the gang's logo, cut out like a sticker, with a soft shadow. Drawn once per gang. */
function emblemTexture(owner) {
  if (m.emblems.has(owner)) return m.emblems.get(owner);
  const c = document.createElement('canvas');
  c.width = c.height = 192;
  const g = c.getContext('2d');
  const tex = new THREE.CanvasTexture(c);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 4;
  const img = new Image();
  img.onload = () => {
    g.shadowColor = 'rgba(15, 14, 13, 0.55)';
    g.shadowBlur = 9;
    g.shadowOffsetY = 6;
    g.drawImage(img, 14, 9, 164, 164);
    tex.needsUpdate = true;
    wake(300);
  };
  img.src = `/logos/${owner}.svg`;
  m.emblems.set(owner, tex);
  return tex;
}

let contestG = null;
let stripeTex = null;
function contestGeo() {
  contestG ??= new THREE.RingGeometry(6.5, 10.5, 48);
  return contestG;
}
/** Red and paper diagonal stripes: a contested place, readable without colour alone. */
function stripeTexture() {
  stripeTex ??= (() => {
    const t = canvasTexture(64, 64, (g) => {
      g.fillStyle = '#f6f1e3';
      g.fillRect(0, 0, 64, 64);
      g.strokeStyle = '#c8201a';
      g.lineWidth = 9;
      for (let i = -64; i < 128; i += 18) { g.beginPath(); g.moveTo(i, 64); g.lineTo(i + 64, 0); g.stroke(); }
    });
    t.wrapS = t.wrapT = THREE.RepeatWrapping;
    t.repeat.set(3, 3);
    return t;
  })();
  return stripeTex;
}

let coinG = null;
let coinM = null;
function coinGeo() {
  coinG ??= new THREE.CylinderGeometry(4.2, 4.2, 1, 18).translate(0, 0.5, 0);
  return coinG;
}
function coinMat() {
  coinM ??= new THREE.MeshStandardMaterial({ color: GOLD, roughness: 0.35, metalness: 0.6 });
  return coinM;
}

/** $4.8k, $950: short enough for a pin. */
function money(n) {
  return n >= 1000 ? `$${(n / 1000).toFixed(n >= 10000 ? 0 : 1)}k` : `$${n}`;
}

// Before any page was opened: a flash that starts at 0 would still be playing on a page that loads fast.
const LONG_AGO = -1e9;

function fly(target, pos, ms = 1100) {
  if (!m.open) {
    // Nobody sees the trip: be there when the curtain opens.
    m.camera.position.copy(pos);
    m.controls.target.copy(target);
    wake();
    return;
  }
  m.flight = {
    from: { pos: m.camera.position.clone(), target: m.controls.target.clone() },
    to: { pos, target },
    start: performance.now(),
    ms: reduced() ? 1 : ms,
  };
}

function homePos() {
  const narrow = Math.min(Math.max(1 / m.camera.aspect, 1), 2.2);
  return HOME.target.clone().lerp(HOME.pos, narrow);
}

function framing(center, size) {
  const narrow = Math.min(Math.max(1 / m.camera.aspect, 1), 1.8);
  const d = (Math.max(size, 60) * 1.7 + 90) * narrow;
  return new THREE.Vector3(center.x, d * 0.85, center.z + d * 0.8);
}

function cityWorld(c) {
  const st = m.states.get(c.state);
  const h = st ? st.mesh.scale.y + st.mesh.position.y : 8;
  return new THREE.Vector3(c.x - CX, h, c.y - CZ);
}

function dispose(obj) {
  obj.traverse((o) => {
    if (o.geometry && o.geometry !== ringGeo) o.geometry.dispose();
    if (o.material) o.material.dispose();
  });
}

function dashTexture() {
  dashTex ??= (() => {
    const t = canvasTexture(64, 4, (g) => {
      g.fillStyle = '#fff';
      g.fillRect(0, 0, 38, 4);
    });
    t.wrapS = THREE.RepeatWrapping;
    return t;
  })();
  return dashTex;
}

function makeRing(color) {
  ringGeo ??= new THREE.RingGeometry(4, 6, 40);
  const ring = new THREE.Mesh(
    ringGeo,
    new THREE.MeshBasicMaterial({
      color, transparent: true, opacity: 0.9, side: THREE.DoubleSide,
      depthWrite: false, blending: THREE.AdditiveBlending,
    }),
  );
  ring.rotation.x = -Math.PI / 2;
  return ring;
}

function makeGlow(color, size) {
  const s = new THREE.Sprite(new THREE.SpriteMaterial({
    map: glowTexture(), color, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
  }));
  s.scale.setScalar(size);
  return s;
}

function makeBeam(color, height, radius) {
  const geo = new THREE.CylinderGeometry(radius * 0.35, radius, height, 16, 1, true);
  geo.translate(0, height / 2, 0);
  const tex = canvasTexture(4, 64, (g, w, h) => {
    const r = g.createLinearGradient(0, 0, 0, h);
    r.addColorStop(0, 'rgba(255,255,255,0)');
    r.addColorStop(1, 'rgba(255,255,255,0.9)');
    g.fillStyle = r;
    g.fillRect(0, 0, w, h);
  });
  const beam = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({
    color, map: tex, transparent: true, opacity: 0.55, depthWrite: false,
    blending: THREE.AdditiveBlending, side: THREE.DoubleSide,
  }));
  beam.renderOrder = 3;
  return beam;
}

function makeArc(from, to, ink) {
  const a = cityWorld(from).setY(cityWorld(from).y + 10);
  const b = cityWorld(to).setY(cityWorld(to).y + 6);
  const len = a.distanceTo(b);
  const mid = a.clone().lerp(b, 0.5).setY(Math.max(a.y, b.y) + 18 + len * 0.35);
  const curve = new THREE.QuadraticBezierCurve3(a, mid, b);
  const tex = dashTexture().clone();
  tex.repeat.set(Math.max(2, len / 9), 1);
  const tube = new THREE.Mesh(
    new THREE.TubeGeometry(curve, 48, 2.2, 6, false),
    new THREE.MeshBasicMaterial({ color: ink, map: tex, transparent: true, alphaTest: 0.5 }),
  );
  const tangent = curve.getTangent(1).normalize();
  const head = new THREE.Mesh(new THREE.ConeGeometry(5.5, 13, 12), new THREE.MeshBasicMaterial({ color: ink }));
  head.quaternion.setFromUnitVectors(UP, tangent);
  head.position.copy(b).addScaledVector(tangent, -5);
  const target = makeRing(new THREE.Color(RED));
  target.position.copy(cityWorld(to)).setY(cityWorld(to).y + 0.9);
  // The attacker's counter rides the arrow from its city to the target.
  const token = new THREE.Sprite(new THREE.SpriteMaterial({ map: emblemTexture(from.owner || 'table'), depthTest: false, fog: false, toneMapped: false }));
  token.scale.set(16, 16, 1);
  token.renderOrder = 5;
  const group = new THREE.Group();
  group.add(tube, head, target, token);
  return { group, tex, target, token, curve, phase: Math.random() };
}

/** The player's load on the road: a thin dashed line through its cities, and a small truck on it. */
function makeTruck(path, at) {
  const stops = path.map((id) => { const p = cityWorld(m.cities.get(id)); return p.setY(p.y + 5); });
  const curve = new THREE.CatmullRomCurve3(stops, false, 'centripetal');
  const tex = dashTexture().clone();
  tex.repeat.set(Math.max(2, curve.getLength() / 7), 1);
  const line = new THREE.Mesh(
    new THREE.TubeGeometry(curve, 24 * (stops.length - 1), 1, 6, false),
    new THREE.MeshBasicMaterial({ color: 0xf6f1e3, map: tex, transparent: true, alphaTest: 0.5 }),
  );
  const icon = canvasTexture(96, 64, (g) => {
    g.fillStyle = '#0f0e0d'; g.fillRect(0, 0, 96, 64);
    g.fillStyle = '#e0261d'; g.fillRect(4, 4, 88, 56);
    g.fillStyle = '#f6f1e3'; g.fillRect(14, 16, 42, 26);
    g.beginPath(); g.moveTo(59, 23); g.lineTo(72, 23); g.lineTo(82, 33); g.lineTo(82, 42); g.lineTo(59, 42); g.fill();
    for (const x of [26, 70]) {
      g.fillStyle = '#0f0e0d'; g.beginPath(); g.arc(x, 45, 8, 0, Math.PI * 2); g.fill();
      g.fillStyle = '#f6f1e3'; g.beginPath(); g.arc(x, 45, 3.5, 0, Math.PI * 2); g.fill();
    }
  });
  const token = new THREE.Sprite(new THREE.SpriteMaterial({ map: icon, depthTest: false }));
  token.scale.set(13.5, 9, 1);
  token.renderOrder = 5;
  const group = new THREE.Group();
  group.add(line, token);
  return { group, tex, icon, token, curve, at: Math.min(Math.max(at / 100, 0.12), 0.88) };
}

/** json: {path: [city ids], at: 0..100}, or "" when nothing is on the road. */
export function setTruck(json) {
  if (!m || (m.truck?.key ?? '') === json) return;
  if (m.truck) {
    m.scene.remove(m.truck.group);
    dispose(m.truck.group);
    m.truck.tex.dispose();
    m.truck.icon.dispose();
    m.truck = null;
  }
  wake();
  if (!json) return;
  const { path, at } = JSON.parse(json);
  if (path.length < 2 || !path.every((id) => m.cities.has(id))) return;
  m.truck = { key: json, ...makeTruck(path, at) };
  m.scene.add(m.truck.group);
}

/** A state's border as line segments, x y z x y z, at the top of a slab one unit high. */
function outline(shapes, abbr) {
  const pos = [];
  const ring = (pts) => {
    const w = pts.map((p) => boardToWorld(p.x, p.y, abbr));
    for (let i = 0; i < w.length; i++) {
      const a = w[i];
      const b = w[(i + 1) % w.length];
      pos.push(a[0], 1, a[1], b[0], 1, b[1]);
    }
  };
  for (const sh of shapes) {
    ring(sh.getPoints(2));
    for (const hole of sh.holes) ring(hole.getPoints(2));
  }
  return pos;
}

function segments(pos, material) {
  const o = new LineSegments2(new LineSegmentsGeometry().setPositions(pos), material);
  o.renderOrder = 1;
  return o;
}

/** Every state's border in one go; they ride on the states' heights like the board itself. */
function mergeOutlines(borders) {
  const pos = [];
  const owner = [];
  borders.forEach((b, k) => {
    for (const v of b) pos.push(v);
    for (let i = 0; i < b.length; i += 6) owner.push(k);
  });
  const mat = lineMaterial({ color: EDGE, linewidth: 1, transparent: true, opacity: 0.5 });
  mat.uniforms.uPose = m.poses;
  mat.vertexShader = mat.vertexShader.replace('void main() {', `${POSED}\nvoid main() {\n  vec2 pose = uPose[int(aState + 0.5)];`);
  for (const end of ['instanceStart', 'instanceEnd']) {
    mat.vertexShader = mat.vertexShader.replace(
      `modelViewMatrix * vec4( ${end}, 1.0 )`,
      `modelViewMatrix * vec4( ${end}.x, ${end}.y * pose.x + pose.y, ${end}.z, 1.0 )`,
    );
  }
  const o = segments(pos, mat);
  o.geometry.setAttribute('aState', new THREE.InstancedBufferAttribute(new Float32Array(owner), 1));
  o.frustumCulled = false;
  m.scene.add(o);
}

export function mount(container, statesJson, citiesJson, onPick, onHover) {
  try {
    const states = JSON.parse(statesJson);
    const cities = JSON.parse(citiesJson);

    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false });
    // A phone draws few points on a dense screen, so it can afford sharp ones. A large window
    // cannot, and a GPU that falls behind steps down on its own (see `pace`).
    const sharp = window.innerWidth < 760 ? 2 : 1.5;
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, sharp));
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(BG);
    scene.fog = new THREE.Fog(BG, 1700, 3200);
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFShadowMap;

    const camera = new THREE.PerspectiveCamera(36, 1, 1, 26000);
    camera.position.copy(HOME.pos);
    mapType();

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.target.copy(HOME.target);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;
    controls.minDistance = 120;
    // Far enough to see the world around America, not so far it shrinks into the dark.
    controls.maxDistance = 5000;
    controls.minPolarAngle = 0.15;
    controls.maxPolarAngle = 1.2;
    controls.minAzimuthAngle = -0.7;
    controls.maxAzimuthAngle = 0.7;
    controls.screenSpacePanning = false;
    controls.mouseButtons = { LEFT: THREE.MOUSE.PAN, MIDDLE: THREE.MOUSE.DOLLY, RIGHT: THREE.MOUSE.ROTATE };
    controls.touches = { ONE: THREE.TOUCH.PAN, TWO: THREE.TOUCH.DOLLY_ROTATE };
    controls.panSpeed = 1.2;
    controls.addEventListener('change', () => {
      if (m) { m.awake = Math.max(m.awake, performance.now() + 400); m.touched = performance.now(); }
      const t = controls.target;
      // Anywhere on the world sheet.
      const x = THREE.MathUtils.clamp(t.x, -1500, 4900);
      const z = THREE.MathUtils.clamp(t.z, -1150, 2300);
      if (x !== t.x || z !== t.z) {
        camera.position.x += x - t.x;
        camera.position.z += z - t.z;
        t.set(x, t.y, z);
      }
    });

    scene.add(new THREE.HemisphereLight(0xffe8c8, 0x140f0a, 0.45));
    const lamp = new THREE.SpotLight(0xffd9a0, 9, 0, 0.62, 0.75, 0);
    lamp.position.set(-60, 980, 260);
    lamp.target.position.set(0, 0, 40);
    lamp.castShadow = true;
    const small = Math.min(innerWidth, innerHeight) < 700;
    lamp.shadow.mapSize.setScalar(small ? 1024 : 2048);
    // The board rarely moves: its shadows are redrawn when it does, see `wake`.
    renderer.shadowMap.autoUpdate = false;
    lamp.shadow.bias = -0.0006;
    scene.add(lamp, lamp.target);

    // The world beyond the lamp: a soft daylight so the world sheet and its relief read.
    const sun = new THREE.DirectionalLight(0xfff0dc, 1.1);
    sun.position.set(-1200, 2400, -900);
    scene.add(sun);

    m = {
      container, renderer, scene, camera, controls, lineMats: [],
      size: new THREE.Vector2(1, 1), emblems: new Map(),
      states: new Map(), cities: new Map(), stateOrder: states.map((s) => s.abbr), cityOrder: cities.map((c) => c.id),
      pickables: [], labels: [], pulses: [], moves: [], flight: null, ready: false,
      hovered: null, player: null, onPick, onHover, born: performance.now(), box: container, world: false, open: false, rehearsed: 0, focus: null, dive: null,
      slips: [], routes: null, crowdGeo: null, mode: 'control', extras: {},
      awake: performance.now() + 4000, drawn: 0, veil: '', veilAt: 0,
      poses: { value: Array.from({ length: POSES }, () => new THREE.Vector2(0.05, 0)) },
      inks: { value: Array.from({ length: POSES }, () => new THREE.Color('#555555').multiplyScalar(0.5)) },
      placer: makePlacer(), touched: performance.now(), small, compiled: null, shadows: true, ranked: [], rankedFor: null,
      // Everything that only means something close up: gone from the view of the whole world.
      towns: new THREE.Group(),
    };
    scene.add(m.towns);
    m.enter = document.createElement('button');
    m.enter.type = 'button';
    m.enter.className = 'map-enter';
    m.enterAt = { ...slot(), shown: true };
    m.enter.addEventListener('click', () => m.focus && onPick('enter', m.focus));
    container.appendChild(m.enter);
    m.wipe = document.createElement('div');
    m.wipe.className = 'ink-wipe';
    container.appendChild(m.wipe);
    m.edgeHot = lineMaterial({ color: GOLD, linewidth: 3.2 });
    // The country is worked out once the player's streets stand, or at once when there are none.
    const country = new Promise((go) => { m.go = go; });
    m.turf = makeTurf(states, cities.map((c) => ({ ...c })), country);
    const blank = turfTexture(canvasTexture(1, 1, (g) => { g.fillStyle = '#555'; g.fillRect(0, 0, 1, 1); }).image);
    m.turfUniforms = {
      uOld: { value: blank }, uCenter: { value: new THREE.Vector2() }, uRadius: { value: 1e5 }, uMute: { value: 0 },
    };
    m.top = topMaterial(blank);
    // The real relief under the gangs' colours, painted in once it arrives.
    // Relief and fonts land close together; the board waits for both and is painted once.
    const repaint = () => { m.paintable = true; m.turfSig = null; if (m.last) update(...m.last.slice(0, 3), false); };
    const relief = new Image();
    const reliefIn = country.then(() => new Promise((done) => { relief.onerror = done; relief.onload = () => {
      const c = document.createElement('canvas');
      c.width = m.turf.W; c.height = m.turf.H;
      const g = c.getContext('2d', { willReadFrequently: true });
      g.drawImage(relief, 0, 0, c.width, c.height);
      m.turf.setRelief(g.getImageData(0, 0, c.width, c.height).data);
      done();
    }; relief.src = fileAt('/atlas/us-relief.webp'); }));
    // Names are written in the page's fonts.
    const late = country.then(() => new Promise((done) => setTimeout(done, 2500)));
    Promise.all([m.turf.ready, Promise.race([Promise.all([reliefIn, document.fonts?.ready]), late])]).then(() => m && repaint());
    reliefIn.then(() => m?.paintable && repaint());

    const svg = '<svg xmlns="http://www.w3.org/2000/svg">' +
      states.map((s) => `<path id="${s.abbr}" d="${s.d}"/>`).join('') + '</svg>';
    const parsed = new SVGLoader().parse(svg);
    const still = reduced();
    const geos = [];
    const borders = [];
    for (const path of parsed.paths) {
      const abbr = path.userData.node.id;
      const shapes = path.toShapes();
      const geo = new THREE.ExtrudeGeometry(shapes, {
        depth: 1, bevelEnabled: false, curveSegments: 2,
      });
      geo.rotateX(Math.PI / 2);
      geo.translate(-CX, 1, -CZ);
      // Put the state back where it lies on the globe; its texture still reads the board.
      const at = geo.attributes.position;
      for (let i = 0; i < at.count; i++) {
        const [wx, wz] = boardToWorld(at.getX(i) + CX, at.getZ(i) + CZ, abbr);
        at.setX(i, wx);
        at.setZ(i, wz);
      }
      geo.computeBoundingBox();
      // What a tap hits, and how high the state stands: the board itself is drawn in one piece.
      const mesh = new THREE.Mesh(geo, HIDDEN);
      mesh.scale.y = still ? 6 : 0.05;
      mesh.userData = { kind: 'state', id: abbr };
      mesh.matrixAutoUpdate = false;
      mesh.updateMatrix();
      const k = geos.push(geo) - 1;
      m.poses.value[k].set(mesh.scale.y, 0);
      borders.push(outline(shapes, abbr));
      const flash = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({
        color: RED, transparent: true, opacity: 0, depthWrite: false,
        polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2,
      }));
      flash.visible = false;
      flash.renderOrder = 2;
      mesh.add(flash);
      scene.add(mesh);
      const bb = geo.boundingBox;
      const center = new THREE.Vector3((bb.min.x + bb.max.x) / 2, 0, (bb.min.z + bb.max.z) / 2);
      const size = Math.max(bb.max.x - bb.min.x, bb.max.z - bb.min.z);
      const riseAt = still ? 0 : m.born + 250 + (center.x + 500) * 1.3 + (center.z + 300) * 0.4;
      m.states.set(abbr, { k, mesh, border: borders[k], hot: null, ink: '', center, size, height: FLAT, lift: 0, key: '', flash, hit: LONG_AGO, riseAt });
      m.pickables.push(mesh);
    }
    mergeBoard(geos);
    mergeOutlines(borders);

    const headGeo = new THREE.SphereGeometry(2.2, 16, 12);
    const poleGeo = new THREE.CylinderGeometry(0.55, 0.55, 1, 6);
    poleGeo.translate(0, 0.5, 0);
    m.poles = new THREE.InstancedMesh(poleGeo, new THREE.MeshBasicMaterial({ color: EDGE, transparent: true, opacity: 0.7 }), cities.length);
    m.heads = new THREE.InstancedMesh(headGeo, new THREE.MeshLambertMaterial(), cities.length);
    m.heads.castShadow = true;
    m.poles.frustumCulled = m.heads.frustumCulled = false;
    m.towns.add(m.poles, m.heads);
    cities.forEach((c, k) => {
      // Keep the board point for the turf texture; the pin goes to the city's place on the globe.
      c.bx = c.x;
      c.by = c.y;
      const [wx, wz] = c.lat != null ? project(c.lon, c.lat) : boardToWorld(c.x, c.y, c.state);
      c.x = wx + CX;
      c.y = wz + CZ;
      const group = new THREE.Group();
      const head = new THREE.Mesh(headGeo, HIDDEN);
      head.position.y = 2;
      m.heads.setColorAt(k, new THREE.Color(PAPER));
      head.userData = { kind: 'city', id: c.id };
      const worth = Math.min(c.income, 4800) / 4800;
      const size = 19 + worth * 13;
      const tall = 4 + worth * 6;
      const emblem = new THREE.Sprite(new THREE.SpriteMaterial({ map: emblemTexture('table'), alphaTest: 0.03, transparent: true, depthWrite: false, fog: false, toneMapped: false }));
      emblem.scale.set(size * COUNTER, size, 1);
      emblem.position.y = tall + size / 2;
      emblem.userData = { kind: 'city', id: c.id };
      group.add(head, emblem);
      const crowd = new THREE.Group();
      group.add(crowd);
      // Map modes: a heat glow, a stack of money, a dotted ring for a rival that may move.
      const halo = makeGlow(RED, 1);
      halo.position.y = 3;
      halo.visible = false;
      const coin = new THREE.Mesh(coinGeo(), coinMat());
      coin.position.set(9, 0, 3);
      coin.scale.y = 2 + worth * 22;
      coin.castShadow = true;
      coin.visible = false;
      const watch = makeRing(PAPER);
      watch.material.blending = THREE.NormalBlending;
      watch.material.opacity = 0.55;
      watch.position.y = 0.7;
      watch.scale.setScalar(2.6);
      watch.visible = false;
      const contest = new THREE.Mesh(contestGeo(), new THREE.MeshBasicMaterial({
        map: stripeTexture(), transparent: true, depthWrite: false, side: THREE.DoubleSide,
      }));
      contest.rotation.x = -Math.PI / 2;
      contest.position.y = 0.9;
      contest.visible = false;
      group.add(halo, coin, watch, contest);
      m.towns.add(group);
      m.cities.set(c.id, {
        ...c, k, group, head, emblem, size, tall, crowd, crowdCount: 0, halo, coin, watch, contest,
        owner: '', heat: 0, phase: Math.random() * 6.3,
        // Where the counter hangs on its pole, so that two of them never cover each other.
        flag: slot(), hang: 0, rise: 0, tuck: 0, stand: -1,
      });
      m.pickables.push(head, emblem);

      const label = document.createElement('div');
      label.className = 'map-label' + (c.big ? ' big' : '');
      label.textContent = c.name;
      label.dataset.money = money(c.income);
      container.appendChild(label);
      const l = { el: label, id: c.id, ...slot() };
      m.labels.push(l);
      m.cities.get(c.id).label = l;
    });

    const ray = new THREE.Raycaster();
    const ndc = new THREE.Vector2();
    let down = null;
    const hit = (e) => {
      const r = renderer.domElement.getBoundingClientRect();
      ndc.set(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
      ray.setFromCamera(ndc, camera);
      return ray.intersectObjects(m.pickables, false)[0]?.object.userData ?? null;
    };
    renderer.domElement.addEventListener('pointermove', (e) => {
      if (e.pointerType !== 'mouse' || m.dive) return;
      const h = hit(e);
      hoverWorld(h ? null : e);
      setHovered(h ? h.kind === 'city' ? m.cities.get(h.id).state : h.id : null);
      for (const c of m.cities.values()) c.hover = h?.kind === 'city' && h.id === c.id;
      container.style.cursor = h ? 'pointer' : 'grab';
      onHover(h?.kind ?? '', h?.id ?? '', e.clientX, e.clientY);
    });
    renderer.domElement.addEventListener('pointerleave', () => {
      setHovered(null);
      onHover('', '', 0, 0);
    });
    renderer.domElement.addEventListener('pointerdown', (e) => { down = [e.clientX, e.clientY]; m.touched = performance.now(); });
    renderer.domElement.addEventListener('pointerup', (e) => {
      if (m.dive || !down || Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 6) return;
      const h = hit(e);
      if (!h) { pickWorld(e); return; }
      if (m.globe?.selected) onPick('country', '');
      if (h.kind === 'state') {
        setHovered(h.id);
        flyToState(h.id);
      } else {
        flyToCity(h.id);
      }
      onHover('', '', 0, 0);
      onPick(h.kind, h.id);
    });

    const resize = () => {
      const w = container.clientWidth || 1;
      const h = container.clientHeight || 1;
      renderer.setSize(w, h, false);
      renderer.domElement.style.width = '100%';
      renderer.domElement.style.height = '100%';
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      m.size.set(w, h);
      for (const mat of m.lineMats) mat.resolution.set(w, h);
      for (const v of [m.dive]) {
        if (!v) continue;
        v.camera.aspect = w / h;
        v.camera.updateProjectionMatrix();
      }
      wake(600);
    };
    new ResizeObserver(resize).observe(container);
    resize();
    camera.position.copy(homePos());

    const timer = new THREE.Timer();
    timer.connect(document);
    const v = new THREE.Vector3();
    const spot = new THREE.Vector3();
    const mat = new THREE.Matrix4();
    // A graphics card short of memory drops the map. The browser gives it back within a moment and
    // three.js loads it all again; when it never does, the player gets a button instead of a hole.
    let gone = 0;
    renderer.domElement.addEventListener('webglcontextlost', () => {
      clearTimeout(gone);
      gone = setTimeout(() => m?.onPick('lost', 'yes'), 4000);
    });
    renderer.domElement.addEventListener('webglcontextrestored', () => {
      clearTimeout(gone);
      m.shadows = true;
      wake(3000);
      m.onPick('lost', '');
    });
    // A GPU that cannot keep up gets fewer pixels rather than a stuttering map.
    const pace = { frames: 0, spent: 0, low: false };
    renderer.setAnimationLoop(() => {
      if (!ready()) return;
      if (m.dive?.home) warmCountry(performance.now());
      const gap = restFor(performance.now());
      if (gap) {
        if (performance.now() - m.drawn < gap - 4) return;
        // A pause is not a slow GPU.
        pace.frames = 0;
        pace.spent = 0;
      }
      m.drawn = performance.now();
      timer.update();
      const raw = Math.max(timer.getDelta(), 0);
      const dt = Math.min(raw, 0.1);
      if (!gap && !pace.low && raw < 0.25 && document.visibilityState === 'visible') {
        pace.frames += 1;
        pace.spent += raw;
        if (pace.frames === 90) {
          if (pace.spent / pace.frames > 0.02 && renderer.getPixelRatio() > 1) {
            const next = renderer.getPixelRatio() > 1.25 ? 1.25 : 1;
            pace.low = next === 1;
            renderer.setPixelRatio(next);
            resize();
          }
          pace.frames = 0;
          pace.spent = 0;
        }
      }
      const k = 1 - Math.exp(-dt * 9);
      const now = performance.now();
      if (m.dive?.home) {
        m.home.draw(now, dt);
        return;
      }
      if (m.dive?.shown) {
        drawDive(now, dt);
        return;
      }

      let moving = false;
      for (const st of m.states.values()) {
        const since = (now - st.hit) / 2400;
        const punch = since < 1 ? Math.sin(since * Math.PI * 3) * (1 - since) * 0.9 : 0;
        const target = now < st.riseAt ? 0.05 : st.height * (1 + punch);
        if (Math.abs(target - st.mesh.scale.y) + Math.abs(st.lift - st.mesh.position.y) > 0.002) {
          moving = true;
          st.mesh.scale.y += (target - st.mesh.scale.y) * (since < 1 ? 0.5 : k);
          st.mesh.position.y += (st.lift - st.mesh.position.y) * k;
          st.mesh.updateMatrix();
          m.poses.value[st.k].set(st.mesh.scale.y, st.mesh.position.y);
        } else if (now < st.riseAt) moving = true;
        st.flash.visible = since < 1;
        if (st.flash.visible) st.flash.material.opacity = 0.85 * (1 - since);
      }

      if (moving) m.awake = Math.max(m.awake, now + 100);
      // Shadows follow the board, not the camera: a pan redraws none.
      if (moving || m.shadows) renderer.shadowMap.needsUpdate = true;
      m.shadows = false;
      const far = m.globe.out;
      m.towns.visible = !far;

      const beat = still ? 0.4 : (now % 1400) / 1400;
      let hung = false;
      for (const c of far ? [] : m.cities.values()) {
        const st = m.states.get(c.state);
        const ground = st ? st.mesh.scale.y + st.mesh.position.y : 6;
        const since = (now - (c.hit ?? LONG_AGO)) / 900;
        const pop = since < 1 ? 1 + Math.sin(since * Math.PI) * 1.6 : 1;
        const flip = (now - (c.flip ?? LONG_AGO)) / 800;
        if (c.next && flip >= 0.5) {
          c.emblem.material.map = c.next;
          c.next = null;
        }
        // The counter glides to the place `layout` gave it.
        const to = c.flag.on ? HANGS[c.flag.at] : null;
        if (to) {
          c.hang += (to[0] - c.hang) * k;
          c.rise += (to[1] * (c.lift ?? 0) - c.rise) * k;
        }
        c.tuck += ((to ? 0 : 1) - c.tuck) * k;
        const size = c.size * (c.grow ?? 1) * (c.hover ? 1.18 : 1) * (since < 1 ? 1 + Math.sin(since * Math.PI) * 0.4 : 1) * (1 - c.tuck);
        c.emblem.visible = c.tuck < 0.97;
        c.emblem.scale.set(size * COUNTER * (flip < 1 ? Math.abs(Math.cos(flip * Math.PI)) : 1), size, 1);
        c.emblem.center.x = 0.5 - c.hang;
        c.emblem.position.y = c.tall + c.rise + size / 2 + (still ? 0 : Math.sin(now / 900 + c.phase) * 0.8);
        const stand = ground + pop * 100 + (c.tall + c.rise) * (1 - c.tuck) * 1000;
        if (Math.abs(stand - c.stand) > 0.01) {
          c.stand = stand;
          hung = true;
          c.group.position.set(c.x - CX, ground, c.y - CZ);
          v.set(1, Math.max(2, (c.tall + c.rise) * (1 - c.tuck)), 1);
          m.poles.setMatrixAt(c.k, mat.compose(c.group.position, NOTURN, v));
          v.setScalar(pop);
          spot.copy(c.group.position).y += 2;
          m.heads.setMatrixAt(c.k, mat.compose(spot, NOTURN, v));
        }
      }
      if (hung) m.poles.instanceMatrix.needsUpdate = m.heads.instanceMatrix.needsUpdate = true;

      if (m.routes && !far && m.routes.group.visible) drive(now, still);

      const mute = m.mode === 'control' ? 0 : 1;
      const mu = m.turfUniforms.uMute;
      if (Math.abs(mu.value - mute) > 0.002) mu.value += (mute - mu.value) * k;
      else mu.value = mute;
      for (const c of m.cities.values()) {
        if (c.contest.visible && !still) c.contest.rotation.z = now / 4000;
      }
      if (m.mode === 'pressure') {
        for (const c of m.cities.values()) {
          if (!c.halo.visible) continue;
          const throb = still ? 1 : c.threat ? 1 + Math.sin(now / 260) * 0.18 : 1 + Math.sin(now / 900 + c.phase) * 0.06;
          c.halo.scale.setScalar(c.haloSize * throb);
        }
      }

      if (m.spread) {
        const t = (now - m.spread) / 1800;
        const u = m.turfUniforms;
        if (t >= 1) {
          if (u.uOld.value !== m.top.map) u.uOld.value.dispose();
          u.uOld.value = m.top.map;
          u.uRadius.value = 1e5;
          m.spread = null;
        } else {
          u.uRadius.value = 4 + (1 - Math.pow(1 - t, 2)) * 230;
        }
      }

      if (m.player) {
        const c = m.cities.get(m.player.id);
        if (c) {
          m.player.group.position.copy(c.group.position);
          m.player.ring.scale.setScalar(1 + beat * 2.5);
          m.player.ring.material.opacity = 0.9 * (1 - beat);
        }
      }
      m.pulses = m.pulses.filter((p) => {
        const t = (now - p.start) / 1400;
        if (t >= 1) { scene.remove(p.ring); p.ring.material.dispose(); return false; }
        p.ring.scale.setScalar(1 + t * 9);
        p.ring.material.opacity = 0.95 * (1 - t);
        return true;
      });
      for (const mv of m.moves) {
        if (!still) mv.tex.offset.x = -now / 900;
        const u = still ? 0.35 : ((now / 4200) + mv.phase) % 1;
        mv.curve.getPoint(0.08 + u * 0.72, mv.token.position);
        mv.token.position.y += 7;
        mv.target.scale.setScalar(1.2 + beat * 1.8);
        mv.target.material.opacity = 0.9 * (1 - beat);
      }
      if (m.truck) {
        // It keeps rolling around where the week left it.
        m.truck.group.visible = !far;
        m.truck.curve.getPoint(m.truck.at + (still ? 0 : Math.sin(now / 1600) * 0.03), m.truck.token.position);
        m.truck.token.position.y += 5;
      }

      if (m.flight) {
        const f = m.flight;
        const t = easeOut((now - f.start) / f.ms);
        camera.position.lerpVectors(f.from.pos, f.to.pos, t);
        controls.target.lerpVectors(f.from.target, f.to.target, t);
        if (t >= 1) m.flight = null;
      }
      controls.update();
      drawGlobe(now);
      // Names and counters look for their places only while something moves.
      if (now < m.awake || moving || m.flight || m.slips.length) layout(now);
      renderer.render(scene, camera);
      raise();
    });

    // The world around America, in the same scene.
    m.globe = { labels: null, names: [], tags: [], out: false, selected: '' };
    country.then(() => buildAtlas({ lang: 'en', small, proj: PROJ })).then(async (atlas) => {
      if (!m) { atlas.dispose(); return; }
      if (m.compiled === null) {
        // Still behind the curtain: they open together.
        m.atlas = atlas;
        scene.add(atlas.group);
        makeGlobeLabels();
        return;
      }
      // Its shaders are prepared aside, so the board never freezes while the world joins it.
      await renderer.compileAsync(atlas.group, camera, scene).catch(() => {});
      m.atlas = atlas;
      scene.add(atlas.group);
      makeGlobeLabels();
      wake(800);
    }).catch((err) => console.error('The world did not load', err)).finally(() => { if (m) m.world = true; });

    m.home = makeHome(m, homeApi());
    window.__ctcRenderer = renderer;
    return true;
  } catch (err) {
    console.error('3D map failed to start', err);
    return false;
  }
}

/** What covers the map right now: a scene hides it whole, a dialog dims it. */
const HIDES = '.scene';
const DIMS = '.stage, .langpick, .extra, .paper-backdrop, .recap-wash, .celebrate.big, .celebrate.echo, .life-backdrop, .lives-backdrop';

/** Milliseconds to leave between two frames: none while the board is in use, long when nobody sees it. */
function restFor(now) {
  if (now - m.veilAt > 200) {
    m.veilAt = now;
    m.veil = document.querySelector(HIDES) ? 'full' : document.querySelector(DIMS) ? 'dim' : '';
  }
  if (m.dive?.home) return m.home.rest(now);
  const busy = now < m.awake || m.flight || m.spread || m.pulses.length || m.slips.length;
  // Behind a page nobody can tell thirty pictures a second from sixty, and a phone has a page to draw.
  if (busy) return m.open && m.veil ? 33 : 0;
  if (m.veil === 'full') return 1000;
  if (m.veil === 'dim') return 125;
  if (m.dive) return now - m.touched < 600 ? 0 : m.small ? 33 : 16;
  // Left alone, a phone keeps its battery: the clouds and the trucks still move smoothly enough.
  if (m.small && now - m.touched > 9000) return 50;
  return 33;
}

/** Full speed for a moment: something on the board is changing. */
function wake(ms = 1500) {
  if (m) m.awake = Math.max(m.awake, performance.now() + ms);
}

/** How long the curtain waits for the world before it opens on America alone. */
const PATIENCE = 9000;
/** Pictures drawn behind the curtain: the first one loads every texture and freezes the page. */
const REHEARSALS = 3;

/**
 * Nothing shows until the whole picture is there: the board, the world around it and their programs
 * on the graphics card. Otherwise America stands alone on black, then the world drops in at once.
 */
function ready() {
  const now = performance.now();
  if (m.open) return true;
  // The page has not said yet whether there is a life, and where it stands. A slow line is no
  // reason to show the whole country first.
  if (m.held && now - m.born < 5 * PATIENCE) return false;
  if (m.start) return openStreets();
  m.go();
  if (m.compiled === null && m.ready && ((m.world && m.paintable) || performance.now() - m.born > PATIENCE)) {
    m.compiled = false;
    m.renderer.compileAsync(m.scene, m.camera).catch(() => {}).finally(() => {
      if (!m) return;
      m.compiled = true;
      wake(4000);
    });
  }
  return m.compiled;
}

/** The curtain opens: the camera is already in place, and the states rise where they can be seen. */
function raise() {
  if (m.open || m.start || ++m.rehearsed < REHEARSALS) return;
  m.open = true;
  const late = performance.now() - m.born;
  for (const st of m.states.values()) {
    if (!st.riseAt) continue;
    st.riseAt += late;
    st.mesh.scale.y = 0.05;
  }
  m.box.classList.add('up');
  wake(4000);
}

/** A life opens on its own streets: they are ready long before the country, which waits behind. */
function openStreets() {
  if (m.start === 'wait') return false;
  const level = m.start;
  m.start = null;
  m.home.begin(level);
  // The first picture loads everything it needs, behind the curtain.
  for (let i = 0; i < 2; i++) m.home.draw(performance.now(), 0);
  m.open = true;
  m.openedAt = performance.now();
  m.box.classList.add('up');
  setTimeout(m.go, 400);
  return true;
}

/**
 * The country behind the streets is prepared while nothing moves, so that the first look at it does
 * not freeze: its colours are printed, its programs built, and one picture of it is drawn unseen.
 */
function warmCountry(now) {
  if (m.warm === 'done' || !m.ready || !m.world || !m.paintable || now - m.openedAt < 1500 || now - m.touched < 700 || m.home.h.trip) return;
  if (!m.warm) {
    m.warm = 'busy';
    refresh();
    riseNow();
    m.compiled = true;
    m.renderer.compileAsync(m.scene, m.camera).catch(() => {}).finally(() => { if (m) { m.warm = 'draw'; m.home.stir(600); } });
  } else if (m.warm === 'draw') {
    m.warm = 'done';
    // The streets are drawn over it before the page shows either.
    m.renderer.shadowMap.needsUpdate = true;
    m.renderer.render(m.scene, m.camera);
    m.home.stir(600);
    m.home.draw(now, 0);
  }
}

/** What happened to the country while the player was in the streets. */
function refresh() {
  if (!m.stale || !m.last) return;
  m.stale = false;
  update(...m.last.slice(0, 3), false, true);
}

/** The states stand up without the show: nobody was looking when the curtain opened. */
function riseNow() {
  for (const st of m.states.values()) {
    if (!st.riseAt) continue;
    st.riseAt = 0;
    st.mesh.scale.y = st.height;
    st.mesh.updateMatrix();
    m.poses.value[st.k].set(st.height, 0);
  }
}

/** What the home view borrows from the map of the country. */
function homeApi() {
  const near = (id, size) => { const c = cityWorld(m.cities.get(id)); return { target: c, pos: framing(c, size) }; };
  const region = (id) => { if (m.cities.has(id)) overCity(id); };
  const country = () => { setHovered(null); m.focus = null; fly(HOME.target.clone(), homePos()); };
  return {
    toScreen, slot, near, region, country,
    still: reduced,
    build: (data) => buildCity(data, emblemTexture),
    controls: (camera) => new OrbitControls(camera, m.renderer.domElement),
    cityAt: (id) => cityWorld(m.cities.get(id)),
    countryDist: () => homePos().distanceTo(HOME.target),
    world: () => fly(HOME.target.clone(), HOME.target.clone().add(new THREE.Vector3(0, 3300, 2500)), 1300),
    travel: (to, ms) => new Promise((done) => {
      fly(to.target, to.pos, ms);
      const wait = () => (m.flight ? requestAnimationFrame(wait) : done());
      wait();
    }),
    back: () => { refresh(); riseNow(); m.touched = performance.now(); m.shadows = true; wake(1500); },
    // The canvas forgets its picture after every frame: draw it again to take one.
    redraw: () => { if (m.dive?.home) m.renderer.render(m.home.h.scene.scene, m.home.h.camera); else m.renderer.render(m.scene, m.camera); },
    // Not from inside a call the page is making: it hears of it right after.
    page: (kind, id) => queueMicrotask(() => m?.onPick(kind, id)),
  };
}

/** The curtain waits until the page knows which life is in play. */
export function hold(on) {
  if (m) m.held = on;
}

/**
 * The player's own streets: json as for `enterCity`, with `home` (see homemap.rs). Called again after
 * everything that changes them. `level` is where the map opens the first time: 0 the streets, 1 the
 * city, 2 the region, 3 the whole country.
 */
export function setHome(json, level) {
  if (!m) return;
  const first = !m.home.ready;
  m.home.setData(json);
  const id = m.home.h.data.id;
  if (!first || !m.cities.has(id)) return;
  if (level >= 2) {
    m.home.h.outLevel = level === 2 ? 'region' : 'country';
    if (level === 2) overCity(id); else resetView();
    m.home.report();
    return;
  }
  const start = level === 1 ? 'city' : 'streets';
  if (m.open) {
    // Behind the first page of the story: no trip, the country is simply gone.
    m.home.begin(start);
    return;
  }
  m.start = 'wait';
  m.home.build();
  const { scene, camera } = m.home.h;
  m.renderer.compileAsync(scene.scene, camera).catch(() => {}).finally(() => { if (m) m.start = start; });
}

/** Back to the player's own streets, from anywhere. */
export async function myStreets(level = 'streets') {
  if (!m?.home.ready) return;
  if (m.dive && !m.dive.home) await leaveCity();
  if (m.globe?.selected) { m.onPick('country', ''); selectCountry(''); }
  await m.home.enter(level);
}

/** One step closer (1) or further (-1): streets, city, region, country, world. */
export function zoomMap(by) {
  if (!m) return;
  if (m.home.ready) m.home.zoom(by);
}

/** A corner of the player's streets changed hands. how: 'lost' | 'won' */
export function cornerNews(id, how) {
  m?.home.corner(id, how);
}

/** The player's name has travelled: 1 the city, 2 the region, 3 the country. */
export function openUp(level) {
  m?.home.open(level);
}

function setHovered(abbr) {
  if (!m || m.hovered === abbr) return;
  wake(600);
  if (m.hovered) {
    const old = m.states.get(m.hovered);
    old.lift = 0;
    if (old.hot) old.hot.visible = false;
  }
  m.hovered = abbr;
  const st = abbr && m.states.get(abbr);
  if (st) {
    st.lift = 2;
    if (!st.hot) st.mesh.add(st.hot = segments(st.border, m.edgeHot));
    st.hot.visible = true;
  }
}

const NOTURN = new THREE.Quaternion();
/** A name or a counter waiting for its place on screen, see labels.js. */
const slot = () => ({ w: 0, h: 0, at: -1, since: 0, on: false, seen: false, top: 0 });
// How a counter may hang from its pole: [sideways, raised], in counter sizes. Centred if it can.
const HANGS = [[0, 0], [0.5, 0], [-0.5, 0], [0.5, 1], [-0.5, 1], [0, 1]];
const spots = Array.from({ length: 24 }, () => [0, 0]);
const at3 = new THREE.Vector3();

/** Projects a place: at3 becomes screen pixels, z its depth in front of the camera (or -1). */
function toScreen(pos, dy, camera, w, h) {
  at3.copy(pos).setY(pos.y + dy).applyMatrix4(camera.matrixWorldInverse);
  const deep = -at3.z;
  at3.applyMatrix4(camera.projectionMatrix);
  at3.set((at3.x * 0.5 + 0.5) * w, (-at3.y * 0.5 + 0.5) * h, deep);
  return at3;
}

function moveTo(it, el, x, y) {
  x = Math.round(x); y = Math.round(y);
  if (x === it.x && y === it.y) return;
  it.x = x; it.y = y;
  el.style.transform = `translate(${x}px, ${y}px) translate(-50%, -50%)`;
}

/** Gone at once, back softly. */
function reveal(it, el, on) {
  if (it.lit === on) return;
  it.lit = on;
  el.style.transition = on ? 'opacity 140ms linear' : 'none';
  el.style.opacity = on ? 1 : 0;
}

function shown(it, el, on, how = 'block') {
  if (it.shown === on) return;
  it.shown = on;
  el.style.display = on ? how : 'none';
}

/** Width and height come from the page once, then again only when the text or its style changes. */
function measure(it, el) {
  if (it.w) return;
  it.w = el.offsetWidth;
  it.h = el.offsetHeight;
  it.top = el.offsetTop;
}

/**
 * Everything written on the map takes its place, the most important first: tags, your own counter
 * and city, the cities by what they are worth (each with its counter, then its name), and last
 * the countries. What finds no room waits for a closer look.
 */
function layout(now) {
  const { camera, placer: P } = m;
  const w = m.size.x;
  const h = m.size.y;
  const g = m.globe;
  const out = g.out;
  camera.updateMatrixWorld();
  const scale = camera.projectionMatrix.elements[5] * h / 2;
  P.start();

  for (const t of g.tags) {
    const wanted = t === g.playable ? out : !!g.selected;
    shown(t, t.el, wanted, 'flex');
    if (!wanted) continue;
    measure(t, t.el);
    const p = toScreen(t.pos, 0, camera, w, h);
    spots[0][0] = p.x; spots[0][1] = p.y - t.h / 2;
    spots[1][0] = p.x; spots[1][1] = p.y + t.h / 2 + 4;
    spots[2][0] = p.x; spots[2][1] = p.y - t.h * 1.6;
    spots[3][0] = p.x; spots[3][1] = p.y + t.h * 1.7;
    const k = Math.max(0, P.place(t, spots, 4));
    t.at = k;
    moveTo(t, t.el, spots[k][0], spots[k][1]);
  }

  const focus = !out && !m.flight && m.focus && m.cities.get(m.focus);
  shown(m.enterAt, m.enter, !!focus);
  if (focus) {
    measure(m.enterAt, m.enter);
    const p = toScreen(focus.group.position, 0, camera, w, h);
    const y = p.y + 14 + m.enterAt.h / 2;
    moveTo(m.enterAt, m.enter, p.x, y);
    // Its style pushes it a little lower (offsetTop), and its shadow a little further.
    const top = y - m.enterAt.h / 2 + m.enterAt.top;
    P.block(p.x - m.enterAt.w / 2, top, p.x + m.enterAt.w / 2 + 4, top + m.enterAt.h + 4);
  }

  m.slips = m.slips.filter((sl) => {
    if (now - sl.born > 9000) { sl.el.remove(); return false; }
    measure(sl, sl.el);
    const c = m.cities.get(sl.id);
    const p = toScreen(c.group.position, c.tall + c.rise + c.size + 6, camera, w, h);
    const y = p.y - sl.h / 2;
    sl.el.style.transform = `translate(${Math.round(p.x)}px, ${Math.round(y)}px) translate(-50%, -50%) rotate(${sl.tilt}deg)`;
    if (!out) P.block(p.x - sl.w / 2, y - sl.h / 2, p.x + sl.w / 2, y + sl.h / 2);
    return true;
  });

  const yours = m.player?.id ?? '';
  if (m.player && !out) {
    const { counter: c, mast, group } = m.player;
    const flat = c.scale.y * scale / toScreen(group.position, 0, camera, w, h).z;
    const grow = Math.min(Math.max(flat, 46), 100) / flat;
    mast.scale.setScalar(grow);
    at3.copy(c.position).multiplyScalar(grow).add(group.position);
    const p = toScreen(at3, 0, camera, w, h);
    const [cw, ch] = [c.scale.x * grow * scale / p.z / 2, c.scale.y * grow * scale / p.z / 2];
    P.block(p.x - cw, p.y - ch, p.x + cw, p.y + ch);
  }

  const wide = camera.position.distanceTo(m.controls.target) < 650;
  const first = `${yours} ${m.focus ?? ''}`;
  if (m.rankedFor !== first) {
    m.rankedFor = first;
    const weight = (c) => (c.id === m.focus ? 4e6 : 0) + (c.id === yours ? 2e6 : 0) + (c.big ? 1e6 : 0) + c.income;
    m.ranked = [...m.cities.values()].sort((a, b) => weight(b) - weight(a));
  }
  for (const c of out ? [] : m.ranked) {
    const l = c.label;
    const base = toScreen(c.group.position, 0, camera, w, h);
    const [bx, by, deep] = [base.x, base.y, base.z];
    const near = deep > 0 && bx > -80 && by > -40 && bx < w + 80 && by < h + 80;
    const named = near && (c.big || wide || yours === c.id || (m.mode === 'pressure' && c.probe));
    shown(l, l.el, named);
    if (!near) continue;

    // Never a speck, never a wall: its size on screen stays readable at every distance.
    const flat = c.size * scale / deep;
    c.grow = Math.min(Math.max(flat, COUNTER_PX[0]), COUNTER_PX[1]) / flat;
    const size = c.size * c.grow;
    const mid = c.tall + size / 2;
    let p = toScreen(c.group.position, mid, camera, w, h);
    const [cx, cy, px] = [p.x, p.y, scale / p.z];
    let ch = size * px;
    let cw = ch * COUNTER;
    const f = c.flag;
    // Counters may touch at the edges, like pieces on a board; they never cover each other.
    f.w = cw * 0.97; f.h = ch * 0.95;
    // Raising the pole by this much lifts the counter by its own height on screen.
    c.lift = (ch * 1.05) / Math.max(0.05, (by - cy) / mid);
    p = toScreen(c.group.position, mid + c.lift, camera, w, h);
    // Nearer to the eye, a raised counter is a little larger.
    const up = size * scale / p.z;
    for (let k = 0; k < HANGS.length; k++) {
      spots[k][0] = HANGS[k][1] ? p.x + HANGS[k][0] * up * COUNTER : cx + HANGS[k][0] * cw;
      spots[k][1] = HANGS[k][1] ? p.y : cy;
    }
    const at = P.place(f, spots, HANGS.length);
    P.settle(f, at, now);
    if (!named) continue;
    if (at >= 0 && HANGS[at][1]) { ch = up; cw = up * COUNTER; }

    measure(l, l.el);
    if (at >= 0) {
      const [fx, fy] = spots[at];
      spots[0][0] = fx; spots[0][1] = fy - ch / 2 - l.h / 2 - 2 - px * 0.8;
      spots[2][0] = fx + cw / 2 + l.w / 2 + 3; spots[2][1] = fy;
      spots[3][0] = fx - cw / 2 - l.w / 2 - 3; spots[3][1] = fy;
    } else {
      spots[0][0] = bx; spots[0][1] = by - l.h / 2 - 7;
      spots[2][0] = bx + l.w / 2 + 8; spots[2][1] = by;
      spots[3][0] = bx - l.w / 2 - 8; spots[3][1] = by;
    }
    spots[1][0] = bx; spots[1][1] = Math.max(by + 7, at < 0 ? 0 : spots[at][1] + ch / 2 + px + 2) + l.h / 2;
    const k = P.place(l, spots, 4);
    const on = P.settle(l, k, now);
    if (k >= 0) moveTo(l, l.el, spots[k][0], spots[k][1]);
    reveal(l, l.el, on);
  }

  // Big countries are named from afar, small ones only up close.
  const dist = camera.position.distanceTo(m.controls.target);
  for (const n of g.names) {
    let show = dist < REACH[Math.min(n.rank, 5)] && n.id !== g.selected;
    if (show) {
      const p = toScreen(n.pos, 0, camera, w, h);
      show = p.z > 0 && p.x > -60 && p.x < w + 60 && p.y > -20 && p.y < h + 20;
      spots[0][0] = p.x; spots[0][1] = p.y;
    }
    shown(n, n.el, show);
    if (!show) continue;
    measure(n, n.el);
    const k = P.place(n, spots, 1);
    const on = P.settle(n, k, now);
    if (k >= 0) moveTo(n, n.el, spots[0][0], spots[0][1]);
    reveal(n, n.el, on);
  }
}
const REACH = [0, 9000, 9000, 5200, 3800, 2700];

/** Something written on the map changed its words or its style: its size must be read again. */
function remeasure() {
  for (const l of m.labels) l.w = 0;
  if (m.enterAt) m.enterAt.w = 0;
}

const ink3 = new THREE.Color();

/** states: [{abbr, owner, ink, pattern}], cities: [{id, owner, ink, pattern, heat}], moves: [{from, to, ink}] */
export function update(statesJson, citiesJson, movesJson, animate = true, unseen = false) {
  if (!m) return;
  m.last = [statesJson, citiesJson, movesJson];
  // Nobody sees the country from the streets: it catches up on the way out, see `refresh`.
  if (m.dive?.home && m.ready && !unseen) { m.stale = true; return; }
  wake();
  remeasure();
  const now = performance.now();
  const live = m.ready && animate;
  const states = new Map(JSON.parse(statesJson).map((s) => [s.abbr, s]));
  for (const s of states.values()) {
    const st = m.states.get(s.abbr);
    if (!st) continue;
    const key = s.ink + s.pattern;
    if (live && st.key && st.key !== key) st.hit = now;
    st.key = key;
    st.ink = s.ink;
    inkState(st, m.mode === 'control' ? s.ink : MUTED);
  }
  const pins = new Map(JSON.parse(citiesJson).map((c) => [c.id, c]));
  let flipped = null;
  for (const c of pins.values()) {
    const pin = m.cities.get(c.id);
    if (!pin) continue;
    const tex = emblemTexture(c.owner);
    if (pin.owner && pin.owner !== c.owner) {
      flipped ??= pin;
      if (live) {
        pin.hit = now;
        pin.flip = now;
        pin.next = tex;
        pulse(c.id, c.owner === 'you' ? 'Good' : 'Bad');
      } else {
        pin.emblem.material.map = tex;
      }
    } else if (!pin.owner) {
      pin.emblem.material.map = tex;
    }
    pin.owner = c.owner;
    pin.ink = c.ink;
    pin.heat = c.heat;
    pin.label.el.dataset.heat = c.heat > 0 ? `🔥 ${c.heat}` : '';
    setCrowd(pin, c.crowd ?? 0);
    m.heads.setColorAt(pin.k, ink3.set(c.ink));
  }
  m.heads.instanceColor.needsUpdate = true;
  const moveList = JSON.parse(movesJson);
  const fronts = moveList.filter((mv) => mv.power && mv.holder && mv.power !== mv.holder).map((mv) => [mv.power, mv.holder]);
  const turfKey = m.cityOrder.map((id) => pins.get(id)?.owner + (pins.get(id)?.name ?? '')).join() + '/' +
    m.stateOrder.map((a) => states.get(a)?.owner).join() + '/' + fronts.join();
  if (turfKey !== m.turfSig && m.paintable) {
    const canvas = m.turf.paint(
      m.cityOrder.map((id) => pins.get(id) ?? null),
      m.stateOrder.map((a) => states.get(a) ?? null),
      fronts,
    );
    const tex = turfTexture(canvas);
    const u = m.turfUniforms;
    if (m.spread && u.uOld.value !== m.top.map) u.uOld.value.dispose();
    if (live && m.turfSig && flipped) {
      u.uOld.value = m.top.map;
      u.uCenter.value.set(flipped.bx ?? flipped.x, flipped.by ?? flipped.y);
      u.uRadius.value = 0;
      m.spread = now;
    } else {
      m.top.map.dispose();
      u.uOld.value = tex;
      m.spread = null;
    }
    m.top.map = tex;
    m.turfSig = turfKey;
    buildRoutes();
  }
  const moves = moveList;
  const sig = moves.map((mv) => mv.from + mv.to + mv.ink).join('|');
  if (sig !== m.moveSig) {
    m.moveSig = sig;
    for (const mv of m.moves) { m.scene.remove(mv.group); dispose(mv.group); mv.tex.dispose(); }
    m.moves = moves
      .filter((mv) => m.cities.has(mv.from) && m.cities.has(mv.to) && mv.from !== mv.to)
      .map((mv) => {
        const arc = makeArc(m.cities.get(mv.from), m.cities.get(mv.to), mv.ink);
        m.scene.add(arc.group);
        return arc;
      });
  }
  m.ready = true;
  applyMode();
}

/** The player's own badge: their face in a red ring, and how many they are. */
function playerTexture(label, crew, face, color) {
  const paint = (g, img) => {
    g.clearRect(0, 0, 220, 240);
    g.save();
    g.shadowColor = 'rgba(15, 14, 13, 0.6)';
    g.shadowBlur = 9;
    g.shadowOffsetY = 6;
    g.fillStyle = '#f6f1e3';
    g.beginPath(); g.arc(110, 106, 96, 0, Math.PI * 2); g.fill();
    g.restore();
    g.fillStyle = '#0f0e0d';
    g.beginPath(); g.arc(110, 106, 89, 0, Math.PI * 2); g.fill();
    g.fillStyle = color || '#e0261d';
    g.beginPath(); g.arc(110, 106, 83, 0, Math.PI * 2); g.fill();
    if (img) {
      g.save();
      g.beginPath(); g.arc(110, 106, 83, 0, Math.PI * 2); g.clip();
      // The head fills the badge: portraits stand on their shoulders.
      const wide = 190;
      const tall = wide * img.height / img.width;
      g.drawImage(img, 110 - wide / 2, 34, wide, tall);
      g.restore();
    }
    g.save();
    g.translate(110, 196);
    g.transform(1, 0, -0.18, 1, 0, 0);
    const text = `${label} ${crew}`;
    g.font = '900 40px "Libre Franklin", sans-serif';
    const half = g.measureText(text).width / 2 + 34;
    g.fillStyle = '#f6f1e3'; g.fillRect(-half - 6, -31, half * 2 + 12, 62);
    g.fillStyle = '#0f0e0d'; g.fillRect(-half, -25, half * 2, 50);
    g.fillStyle = '#f6f1e3';
    g.textBaseline = 'middle';
    g.fillText(text, 26 - half, 2);
    // A small figure for "people", so the number reads as the crew without words.
    g.beginPath(); g.arc(half - 20, -9, 6.5, 0, Math.PI * 2); g.fill();
    g.beginPath(); g.arc(half - 20, 14, 11, Math.PI, 0); g.fill();
    g.restore();
  };
  let draw = null;
  const tex = canvasTexture(220, 240, (g) => { draw = g; paint(g, null); });
  const img = new Image();
  img.onload = () => { paint(draw, img); tex.needsUpdate = true; wake(300); };
  img.src = `/cast/${face}.webp`;
  return tex;
}

export function setPlayer(cityId, crew = 1, label = 'YOU', face = 'you', color = '') {
  if (!m) return;
  const key = `${cityId}|${crew}|${label}|${face}|${color}`;
  if (m.player?.key === key) return;
  if (m.player) {
    m.scene.remove(m.player.group);
    m.player.counter.material.map.dispose();
    dispose(m.player.group);
    m.labels.forEach((l) => l.el.classList.remove('mine'));
    remeasure();
    m.player = null;
  }
  if (!cityId || !m.cities.has(cityId)) return;
  // The gang's own colour; black would vanish on the map's shadows.
  const ink = color && color !== '#23211e' ? new THREE.Color(color).getHex() : RED;
  const group = new THREE.Group();
  const counter = new THREE.Sprite(new THREE.SpriteMaterial({ map: playerTexture(label, crew, face, color), depthTest: false, fog: false, toneMapped: false }));
  counter.scale.set(25, 27.3, 1);
  counter.position.set(-23, 25, 0);
  counter.renderOrder = 6;
  const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.8, 0.8, 22, 8), new THREE.MeshBasicMaterial({ color: ink }));
  stem.position.set(-11, 8, 0);
  stem.rotation.z = 0.95;
  const glow = makeGlow(ink, 26);
  glow.position.y = 2;
  const ring = makeRing(ink);
  ring.position.y = 0.6;
  const mast = new THREE.Group();
  mast.add(stem, counter);
  group.add(glow, mast, ring);
  m.scene.add(group);
  m.player = { id: cityId, key, group, ring, counter, mast };
  wake();
  m.labels.forEach((l) => l.el.classList.toggle('mine', l.id === cityId));
  remeasure();
}

export async function flyToCity(cityId) {
  if (!m || !m.cities.has(cityId)) return;
  if (m.dive?.home) await m.home.leave('region');
  overCity(cityId);
}

function overCity(cityId) {
  m.focus = cityId;
  m.enter.textContent = (m.enterLabel ?? 'Enter {city} ▸').replace('{city}', m.cities.get(cityId).name);
  remeasure();
  m.touched = performance.now();
  const c = cityWorld(m.cities.get(cityId));
  fly(new THREE.Vector3(c.x, c.y, c.z), framing(c, 150));
}

export function flyToState(abbr) {
  const st = m?.states.get(abbr);
  if (!st) return;
  m.focus = null;
  fly(st.center.clone().setY(st.height), framing(st.center, st.size));
}

export function resetView() {
  if (!m) return;
  if (m.dive?.home) { m.home.leave('country'); return; }
  setHovered(null);
  m.focus = null;
  fly(HOME.target.clone(), homePos());
}

/** tone: Good | Bad | Plain */
export function pulse(cityId, tone) {
  if (!m || !m.cities.has(cityId) || m.dive?.home) return;
  const color = tone === 'Bad' ? RED : tone === 'Good' ? GOLD : PAPER;
  const ring = makeRing(color);
  const c = m.cities.get(cityId);
  ring.position.copy(c.group.position).setY(c.group.position.y + 0.8);
  m.scene.add(ring);
  m.pulses.push({ ring, start: performance.now() });
}

function drawDive(now, dt) {
  const d = m.dive;
  d.city.update(now, dt);
  d.controls.update(dt);
  layoutDive(d, now);
  if (d.city.fresh) { d.city.fresh = false; m.renderer.shadowMap.needsUpdate = true; }
  m.renderer.render(d.city.scene, d.camera);
}

/** The names of the city's places. */
function layoutDive(d, now) {
  const { placer: P } = m;
  const w = m.size.x;
  const h = m.size.y;
  d.camera.updateMatrixWorld();
  P.start();
  // The page's bars lie over the city: no name goes behind them. They are read again once a second.
  if (!(now - d.barsAt < 1000)) {
    d.barsAt = now;
    const box = m.container.getBoundingClientRect();
    d.top = 0;
    const bar = document.querySelector('.divebar')?.getBoundingClientRect();
    if (bar) d.top = bar.bottom - box.top;
    // The middle of the city sits in the middle of what the bars leave free.
    const deck = document.querySelector('.deck')?.getBoundingClientRect();
    const wide = bar && bar.width > w * 0.7;
    const shift = wide ? Math.round((d.top - (deck ? box.bottom - deck.top : 0)) / 2) : 0;
    if (shift !== d.shift || w !== d.forW || h !== d.forH) {
      Object.assign(d, { shift, forW: w, forH: h });
      if (shift) d.camera.setViewOffset(w, h, 0, -shift, w, h);
      else d.camera.clearViewOffset();
      d.camera.updateMatrixWorld();
    }
  }
  P.block(-1e5, -1e5, 1e5, d.top);
  // Nor past the sides of the screen.
  P.block(-1e5, -1e5, 0, 1e5);
  P.block(w, -1e5, 1e5, 1e5);
  // Every pin's diamond stays free of the other names.
  for (const p of d.pins) {
    const at = toScreen(p.pos, 0, d.camera, w, h);
    p.sx = at.x; p.sy = at.y;
    p.near = at.z > 0;
    shown(p, p.el, p.near, 'flex');
    if (!p.near) continue;
    P.block(p.sx - 18, p.sy - 38, p.sx + 18, p.sy);
    if (p.sx !== p.x || p.sy !== p.y) {
      p.x = p.sx; p.y = p.sy;
      p.el.style.transform = `translate(${p.sx.toFixed(1)}px, ${p.sy.toFixed(1)}px) translate(-50%, -100%)`;
    }
  }
  namePins(d, now);
}

function namePins(d, now) {
  const { placer: P } = m;
  for (const p of d.pins) {
    if (!p.near) continue;
    const it = p.name;
    if (!it.w) { it.w = p.span.offsetWidth; it.h = p.span.offsetHeight; }
    const [x, y] = [p.sx, p.sy - 19];
    const off = 10;
    spots[0][0] = x; spots[0][1] = y - 12 - off - it.h / 2;
    spots[1][0] = x; spots[1][1] = y + 12 + off + it.h / 2;
    spots[2][0] = x + 13 + off + it.w / 2; spots[2][1] = y;
    spots[3][0] = x - 13 - off - it.w / 2; spots[3][1] = y;
    spots[4][0] = x; spots[4][1] = y - 16 - off - it.h * 1.5;
    const k = P.place(it, spots, 5);
    const on = P.settle(it, k, now, 500);
    // The name leaves its spot above the diamond only to make room for another.
    const to = k < 0 ? '' : `translate(${Math.round(spots[k][0] - x)}px, ${Math.round(spots[k][1] - spots[0][1])}px)`;
    if (to !== it.to) { it.to = to; p.span.style.translate = k < 0 ? '' : `${Math.round(spots[k][0] - x)}px ${Math.round(spots[k][1] - spots[0][1])}px`; }
    reveal(it, p.span, on);
  }
}

function wipe(cover, title, kicker) {
  const r = m.container.getBoundingClientRect();
  const at = m.wipeAt ?? [r.width / 2, r.height / 2];
  m.wipe.innerHTML = '';
  if (title) {
    const k = document.createElement('span');
    k.textContent = kicker ?? '';
    const b = document.createElement('b');
    b.textContent = title;
    m.wipe.append(k, b);
  }
  m.wipe.style.display = 'flex';
  const shut = `circle(0px at ${at[0]}px ${at[1]}px)`;
  const open = `circle(${Math.hypot(r.width, r.height)}px at ${at[0]}px ${at[1]}px)`;
  return m.wipe.animate(
    [{ clipPath: cover ? shut : open }, { clipPath: cover ? open : shut }],
    { duration: reduced() ? 1 : 560, easing: 'cubic-bezier(.7,0,.3,1)', fill: 'forwards' },
  ).finished;
}

/** data: see dive.js. Flies in, wipes to the city at night. A city that fails gives the map back. */
export async function enterCity(json) {
  if (m?.dive?.home) await m.home.leave('region');
  if (!m || m.dive) return;
  try {
    await openCity(json);
  } catch (err) {
    console.error('The city did not open', err);
    const d = m.dive;
    for (const p of d?.pins ?? []) p.el.remove();
    for (const el of m.container.querySelectorAll('.place-pin')) el.remove();
    d?.controls.dispose();
    d?.city?.dispose();
    m.dive = null;
    m.controls.enabled = true;
    m.container.classList.remove('diving');
    m.wipe.style.display = 'none';
    m.touched = performance.now();
    wake(900);
    m.onPick('dive', '');
  }
}

async function openCity(json) {
  wake(3000);
  const data = JSON.parse(json);
  const pin = m.cities.get(data.id);
  m.focus = null;
  if (pin) {
    const v = pin.group.position.clone().project(m.camera);
    m.wipeAt = [(v.x * 0.5 + 0.5) * m.container.clientWidth, (-v.y * 0.5 + 0.5) * m.container.clientHeight];
  }
  const camera = new THREE.PerspectiveCamera(40, m.camera.aspect, 1, 3000);
  const narrow = Math.min(Math.max(1 / m.camera.aspect, 1), 2.1);
  // Held upright, a phone looks down one avenue, from higher up: the whole width of the city fits.
  if (narrow > 1.4) camera.position.set(110, 395, 330).multiplyScalar(narrow);
  else camera.position.set(300, 250, 330).multiplyScalar(narrow);
  const controls = new OrbitControls(camera, m.renderer.domElement);
  controls.enableDamping = true;
  controls.addEventListener('start', () => { m.touched = performance.now() + 1e6; });
  controls.addEventListener('end', () => { m.touched = performance.now(); });
  controls.autoRotate = !reduced() && narrow <= 1.4;
  controls.autoRotateSpeed = 0.5;
  controls.minDistance = 110;
  controls.maxDistance = 720 * narrow;
  controls.maxPolarAngle = 1.3;
  controls.screenSpacePanning = false;
  controls.enabled = false;
  controls.addEventListener('start', () => { controls.autoRotate = false; });
  m.dive = { camera, controls, shown: false, pins: [], city: null };
  m.touched = performance.now();
  await wipe(true, data.name, data.kicker);
  m.dive.city = buildCity(data, emblemTexture);
  m.dive.ink = data.ink;
  m.dive.city.scene.fog.near *= narrow;
  m.dive.city.scene.fog.far *= narrow;
  await m.renderer.compileAsync(m.dive.city.scene, camera).catch(() => {});
  m.dive.pins = m.dive.city.places.map((p) => {
    const el = document.createElement('button');
    el.type = 'button';
    el.className = 'place-pin place-' + p.id;
    el.innerHTML = `<i><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${p.icon}"/></svg></i>`;
    const t = document.createElement('span');
    t.textContent = p.label;
    el.appendChild(t);
    el.addEventListener('click', () => m.onPick('place', p.id));
    m.container.appendChild(el);
    return { id: p.id, pos: p.pos, of: p, el, span: t, name: slot() };
  });
  stylePlacePins();
  // A name shows once it has room, never before.
  for (const p of m.dive.pins) p.span.style.opacity = 0;
  m.dive.city.setMode?.(m.mode);
  m.controls.enabled = false;
  controls.enabled = true;
  m.dive.shown = true;
  m.container.classList.add('diving');
  m.onPick('dive', data.id);
  await wipe(false);
  m.wipe.style.display = 'none';
}

export async function leaveCity() {
  if (!m?.dive?.shown) return;
  if (m.dive.home) { await m.home.leave('region'); return; }
  const d = m.dive;
  m.wipeAt = null;
  await wipe(true);
  for (const p of d.pins) p.el.remove();
  d.controls.dispose();
  d.city.dispose();
  m.dive = null;
  m.touched = performance.now();
  wake(900);
  m.controls.enabled = true;
  m.container.classList.remove('diving');
  m.onPick('dive', '');
  await wipe(false);
  m.wipe.style.display = 'none';
}

/** A place changed hands: its ground, its pin. */
export function setPlaces(json) {
  if (!m?.dive?.city) return;
  m.dive.city.setPlaces(JSON.parse(json));
  stylePlacePins();
}

function stylePlacePins() {
  for (const p of m.dive.pins) {
    p.el.classList.toggle('mine', p.of.holder === 'you');
    p.el.classList.toggle('theirs', p.of.holder === 'gang');
    p.el.style.setProperty('--gang', m.dive.ink);
  }
}

export function setEnterLabel(text) {
  if (m) m.enterLabel = text;
}

const TRUCK_REACH = 230;

/** Every city sends trucks to its nearest sister city held by the same gang. */
function buildRoutes() {
  if (m.routes) {
    m.towns.remove(m.routes.group);
    dispose(m.routes.group);
    m.routes.cabs.dispose();
  }
  const trucks = [];
  const seen = new Set();
  const list = [...m.cities.values()];
  // All the roads are one dashed line, all the trucks one instanced box, all their lamps one cloud.
  const road = { position: [], color: [], lineDistance: [] };
  for (const a of list) {
    let best = null;
    let bd = TRUCK_REACH;
    for (const b of list) {
      if (b === a || b.owner !== a.owner) continue;
      const d = Math.hypot(a.x - b.x, a.y - b.y);
      if (d < bd) { bd = d; best = b; }
    }
    if (!best) continue;
    const key = [a.id, best.id].sort().join();
    if (seen.has(key)) continue;
    seen.add(key);
    const from = new THREE.Vector3(a.x - CX, 9.4, a.y - CZ);
    const to = new THREE.Vector3(best.x - CX, 9.4, best.y - CZ);
    const mid = from.clone().lerp(to, 0.5).setY(9.4 + bd * 0.08);
    const curve = new THREE.QuadraticBezierCurve3(from, mid, to);
    const lit = new THREE.Color(a.ink).lerp(new THREE.Color(0xffffff), 0.45);
    const pts = curve.getPoints(32);
    let far = 0;
    for (let i = 0; i + 1 < pts.length; i++) {
      road.position.push(...pts[i].toArray(), ...pts[i + 1].toArray());
      road.color.push(...lit.toArray(), ...lit.toArray());
      road.lineDistance.push(far, far += pts[i].distanceTo(pts[i + 1]));
    }
    trucks.push({ curve, lit, ms: 2600 + bd * 40, phase: Math.random() * 2 });
  }
  const geo = new THREE.BufferGeometry();
  for (const [name, size] of [['position', 3], ['color', 3], ['lineDistance', 1]]) {
    geo.setAttribute(name, new THREE.Float32BufferAttribute(road[name], size));
  }
  const roads = new THREE.LineSegments(geo, new THREE.LineDashedMaterial({
    vertexColors: true, dashSize: 4, gapSize: 3, transparent: true, opacity: 0.75,
  }));
  const cabs = new THREE.InstancedMesh(new THREE.BoxGeometry(2.2, 1.8, 4.6), new THREE.MeshBasicMaterial(), trucks.length);
  trucks.forEach((r, i) => cabs.setColorAt(i, r.lit));
  const lampGeo = new THREE.BufferGeometry();
  lampGeo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(trucks.length * 3), 3));
  const lamps = new THREE.Points(lampGeo, new THREE.PointsMaterial({
    map: glowTexture(), color: 0xfff2d0, size: 7 * m.camera.projectionMatrix.elements[5],
    transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
  }));
  for (const o of [cabs, lamps, roads]) o.frustumCulled = false;
  const group = new THREE.Group();
  group.add(roads, cabs, lamps);
  m.towns.add(group);
  m.routes = { group, roads, cabs, lamps, trucks };
}

const way = new THREE.Vector3();
const spotOn = new THREE.Vector3();
const turn = new THREE.Quaternion();
const cab = new THREE.Matrix4();
const ONE = new THREE.Vector3(1, 1, 1);

function drive(now, still) {
  const { trucks, cabs, lamps } = m.routes;
  const lampAt = lamps.geometry.attributes.position;
  trucks.forEach((r, i) => {
    const t = ((still ? 0 : now / r.ms) + r.phase) % 2;
    const u = t < 1 ? t : 2 - t;
    r.curve.getPoint(u, spotOn);
    r.curve.getTangent(u, way);
    if (t >= 1) way.negate();
    turn.setFromAxisAngle(UP, Math.atan2(way.x, way.z));
    cabs.setMatrixAt(i, cab.compose(spotOn, turn, ONE));
    way.setY(0).normalize();
    lampAt.setXYZ(i, spotOn.x + way.x * 3, spotOn.y, spotOn.z + way.z * 3);
  });
  cabs.instanceMatrix.needsUpdate = true;
  lampAt.needsUpdate = true;
}

/** A few small figures at the foot of a city: the other players working it. */
function setCrowd(pin, n) {
  const count = Math.min(n, 8);
  if (pin.crowdCount === count) return;
  pin.crowdCount = count;
  m.crowdGeo ??= {
    body: new THREE.CylinderGeometry(0.7, 0.9, 3.2, 6).translate(0, 1.6, 0),
    head: new THREE.SphereGeometry(0.85, 8, 6).translate(0, 3.9, 0),
    mat: new THREE.MeshBasicMaterial({ color: PAPER }),
  };
  pin.crowd.clear();
  for (let i = 0; i < count; i++) {
    const a = (i / count) * Math.PI * 2 + pin.phase;
    const person = new THREE.Group();
    person.add(new THREE.Mesh(m.crowdGeo.body, m.crowdGeo.mat), new THREE.Mesh(m.crowdGeo.head, m.crowdGeo.mat));
    person.position.set(Math.cos(a) * 7, 0, Math.sin(a) * 7);
    pin.crowd.add(person);
  }
}

/** A clipping lands on a city. tone: Bad | Good | Plain */
export function headline(cityId, text, tone) {
  if (!m || !m.cities.has(cityId) || m.dive?.home) return;
  const el = document.createElement('div');
  el.className = 'map-slip ' + (tone === 'Bad' ? 'bad' : tone === 'Good' ? 'good' : 'plain');
  el.textContent = text;
  m.container.appendChild(el);
  m.slips.push({ el, w: 0, id: cityId, born: performance.now(), tilt: Math.random() * 6 - 3 });
}

/**
 * The information mode. control: who holds what. pressure: police heat, announced moves (known)
 * and rivals that could move (unknown). money: what cities are worth and the routes between them.
 * extras: {home, threat, watch: [city ids]}. The camera and the selection stay where they are.
 */
export function setMode(mode, extrasJson) {
  if (!m) return;
  // The page says this again every few seconds; the same words must not wake a map at rest.
  const said = mode + '|' + extrasJson;
  if (m.said === said) return;
  m.said = said;
  m.mode = MODES.includes(mode) ? mode : 'control';
  try { m.extras = JSON.parse(extrasJson || '{}'); } catch { m.extras = {}; }
  wake(900);
  applyMode();
}

function applyMode() {
  const mode = m.mode;
  m.shadows = true;
  remeasure();
  for (const k of MODES) m.container.classList.toggle('mode-' + k, k === mode);
  for (const st of m.states.values()) {
    if (st.ink) inkState(st, mode === 'control' ? st.ink : MUTED);
  }
  const moved = new Set(m.moves.length ? JSON.parse(m.last?.[2] ?? '[]').map((mv) => mv.to) : []);
  const watch = new Set(m.extras.watch ?? []);
  const probes = new Set(m.extras.probes ?? []);
  ensureRoutes();
  for (const c of m.cities.values()) {
    const home = c.id === m.extras.home;
    c.threat = home && !!m.extras.threat;
    const heat = c.heat ?? 0;
    c.halo.visible = mode === 'pressure' && (heat > 0 || c.threat);
    c.haloSize = 10 + Math.min(heat, 100) * 0.55 + (c.threat ? 24 : 0);
    c.halo.scale.setScalar(c.haloSize);
    c.coin.visible = mode === 'money';
    c.watch.visible = mode === 'pressure' && watch.has(c.id) && !moved.has(c.id);
    c.contest.visible = mode !== 'money' && moved.has(c.id);
    c.probe = probes.has(c.id);
    const label = c.label?.el;
    if (label) {
      label.classList.toggle('probe', c.probe);
      label.dataset.probe = m.extras.probe ?? 'File';
    }
    c.emblem.material.color.set(mode === 'control' || home ? 0xffffff : 0x9a9488);
  }
  for (const mv of m.moves) mv.group.visible = mode !== 'money';
  if (m.corridors) m.corridors.visible = mode === 'money';
  if (m.routes) {
    m.routes.group.visible = mode !== 'pressure';
    m.routes.roads.material.opacity = mode === 'money' ? 1 : 0.75;
  }
  m.dive?.city?.setMode?.(mode);
  m.home?.setMode(mode);
  for (const p of m.dive?.pins ?? []) p.name.w = 0;
}

/** The names over the fog, the "your campaign" tag on America and the tag of a picked country. */
function makeGlobeLabels() {
  const g = m.globe;
  const a = m.atlas;
  if (!a || g.names.length) return;
  if (g.labels) a.setLang(g.labels.lang);
  const tag = (cls, pos) => {
    const el = document.createElement('div');
    el.className = 'world-tag ' + cls;
    el.style.display = 'none';
    m.container.appendChild(el);
    const t = { el, pos, ...slot(), shown: false };
    g.tags.push(t);
    return t;
  };
  const home = a.centre('USA');
  g.playable = tag('playable', home ? home.pos.clone() : new THREE.Vector3());
  g.pickTag = tag('soon', new THREE.Vector3());
  g.names = a.names.map((n) => {
    const el = document.createElement('div');
    el.className = 'world-name rank-' + Math.min(n.rank, 5);
    el.textContent = n.text;
    el.style.display = 'none';
    m.container.appendChild(el);
    return { ...n, el, ...slot(), shown: false };
  });
  const hover = document.createElement('div');
  hover.className = 'world-hover';
  hover.style.display = 'none';
  m.container.appendChild(hover);
  g.hover = hover;
  writeGlobeLabels();
}

function writeGlobeLabels() {
  const g = m.globe;
  if (!g.labels || !g.playable) return;
  g.playable.el.innerHTML = '';
  const b = document.createElement('b');
  b.textContent = g.labels.us;
  const s = document.createElement('span');
  s.textContent = g.labels.playable;
  g.playable.el.append(b, s);
  g.playable.w = 0;
  for (const n of g.names) {
    n.el.textContent = m.atlas.name(n.country);
    n.w = 0;
  }
}

/** labels: {lang, us, playable, soon}, in the player's language. */
export function setWorld(json) {
  if (!m) return;
  const labels = JSON.parse(json);
  m.globe.labels = labels;
  if (m.atlas) {
    m.atlas.setLang(labels.lang);
    writeGlobeLabels();
  }
}

/** Back to America. */
export function leaveWorld() {
  if (!m) return;
  // Tell the page too, so a fogged country's card closes with the flight home.
  if (m.globe?.selected) m.onPick('country', '');
  selectCountry('');
  resetView();
}

/** Highlights a country under the fog and names it Coming Soon, or clears it with ''. */
export function selectCountry(id) {
  const g = m?.globe;
  const a = m?.atlas;
  if (!g || !a) return;
  g.selected = id && id !== 'USA' ? id : '';
  a.select(g.selected || null);
  const c = g.selected ? a.countries.find((x) => x.id === g.selected) : null;
  const t = g.pickTag;
  wake(900);
  if (!c) return;
  t.w = 0;
  t.at = -1;
  const at = a.centre(g.selected);
  t.pos.copy(at.pos);
  t.el.innerHTML = '';
  const b = document.createElement('b');
  b.textContent = a.name(c);
  const s = document.createElement('span');
  s.textContent = g.labels?.soon ?? 'Coming soon';
  t.el.append(b, s);
  // Over America a tap just past the border names the country; it does not drag the camera away.
  if (m.camera.position.distanceTo(m.controls.target) < WORLD_AT) return;
  const d = Math.max(at.size, 300) * 1.5 + 500;
  const target = at.pos.clone().setY(0);
  fly(target, target.clone().add(new THREE.Vector3(0, d * 0.85, d * 0.7)), 1000);
}

function countryAt(e) {
  if (!m.atlas) return null;
  const r = m.renderer.domElement.getBoundingClientRect();
  const ndc = new THREE.Vector2(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
  const ray = new THREE.Raycaster();
  ray.setFromCamera(ndc, m.camera);
  const hit = ray.intersectObject(m.atlas.mesh, false)[0];
  return hit?.uv ? m.atlas.pick(hit.uv) : null;
}

function pickWorld(e) {
  const c = countryAt(e);
  if (c && c.id !== 'USA') m.onPick('country', `${c.id}|${m.atlas.name(c)}`);
  else if (m.globe.selected) m.onPick('country', '');
}

/** On a mouse, a country under the pointer says what it is. e = null hides the tag. */
function hoverWorld(e) {
  const el = m.globe?.hover;
  if (!el) return;
  const c = e && countryAt(e);
  if (!c || c.id === 'USA') {
    el.style.display = 'none';
    return;
  }
  const soon = m.globe.labels?.soon ?? 'Coming soon';
  el.className = 'world-hover';
  el.textContent = `${m.atlas.name(c)} · ${soon}`;
  const r = m.container.getBoundingClientRect();
  el.style.transform = `translate(${Math.round(e.clientX - r.left + 14)}px, ${Math.round(e.clientY - r.top + 14)}px)`;
  el.style.display = 'block';
}

/** Every frame: the fog drifts and the world mode follows the camera. */
function drawGlobe(now) {
  const dist = m.camera.position.distanceTo(m.controls.target);
  m.scene.fog.near = Math.max(1700, dist * 1.4);
  m.scene.fog.far = Math.max(3200, dist * 3.4);
  // The further out, the more the camera looks straight down: the horizon never comes into view.
  m.controls.maxPolarAngle = THREE.MathUtils.lerp(1.2, 0.7, THREE.MathUtils.smoothstep(dist, 1200, 4600));
  const g = m.globe;
  const a = m.atlas;
  if (!g || !a) return;
  a.tick(now / 1000);
  const out = dist > WORLD_AT;
  if (out !== g.out) {
    g.out = out;
    m.onPick('world', out ? 'on' : '');
    m.home.report();
    wake(600);
  }
}

/** Highways, rail lines and ports, built once from the mode data and shown in the Money mode. */
function ensureRoutes() {
  const routes = m.extras.routes;
  if (m.corridors || !routes?.length) return;
  const group = new THREE.Group();
  const at = (id) => {
    const c = m.cities.get(id);
    if (!c) return null;
    const st = m.states.get(c.state);
    return new THREE.Vector3(c.x - CX, (st?.height ?? 8) + 1.4, c.y - CZ);
  };
  const road = lineMaterial({ color: 0x121110, linewidth: 4.5 });
  const lane = lineMaterial({ color: 0xf6f1e3, linewidth: 1.6 });
  const rail = lineMaterial({ color: 0x121110, linewidth: 2 });
  const ties = lineMaterial({ color: 0x121110, linewidth: 5, dashed: true, dashSize: 1.2, gapSize: 3.2 });
  const laid = { road: [], rail: [] };
  for (const r of routes) {
    const pos = laid[r.kind === 'rail' ? 'rail' : 'road'];
    for (let i = 0; i + 1 < r.cities.length; i++) {
      const a = at(r.cities[i]);
      const b = at(r.cities[i + 1]);
      if (!a || !b) continue;
      if (r.kind === 'rail') { a.y += 0.6; b.y += 0.6; a.x += 1.6; b.x += 1.6; }
      pos.push(a.x, a.y, a.z, b.x, b.y, b.z);
    }
  }
  for (const [kind, mats] of [['road', [road, lane]], ['rail', [rail, ties]]]) {
    if (!laid[kind].length) continue;
    for (const mat of mats) {
      const line = segments(laid[kind], mat);
      if (mat.dashed) line.computeLineDistances();
      group.add(line);
    }
  }
  const anchor = canvasTexture(64, 64, (g) => {
    g.fillStyle = '#121110';
    g.beginPath(); g.arc(32, 32, 30, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#f6f1e3';
    g.font = 'bold 40px serif';
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    g.fillText('⚓', 32, 35);
  });
  for (const id of m.extras.ports ?? []) {
    const p = at(id);
    if (!p) continue;
    const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: anchor, depthWrite: false }));
    s.scale.setScalar(9);
    s.position.copy(p).add(new THREE.Vector3(-9, 5, 4));
    group.add(s);
  }
  group.visible = false;
  m.towns.add(group);
  m.corridors = group;
}
