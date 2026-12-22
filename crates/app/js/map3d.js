import * as THREE from 'three';
import { SVGLoader } from 'three/addons/loaders/SVGLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { LineSegments2 } from 'three/addons/lines/LineSegments2.js';
import { LineSegmentsGeometry } from 'three/addons/lines/LineSegmentsGeometry.js';
import { LineMaterial } from 'three/addons/lines/LineMaterial.js';
import { makeTurf, MAP_W, MAP_H } from '/js/turf.js';
import { buildCity } from '/js/dive.js';
import { buildAtlas } from '/js/atlas.js';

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
const COUNTER = 1.6;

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
  const mat = new THREE.MeshStandardMaterial({ map: tex, roughness: 0.55 });
  mat.onBeforeCompile = (sh) => {
    Object.assign(sh.uniforms, m.turfUniforms);
    sh.fragmentShader = sh.fragmentShader
      .replace('#include <common>', '#include <common>\nuniform sampler2D uOld;\nuniform vec2 uCenter;\nuniform float uRadius;\nuniform float uMute;')
      .replace('#include <map_fragment>', TURF_GLSL);
  };
  return mat;
}

function sideMaterial(ink) {
  if (m.sides.has(ink)) return m.sides.get(ink);
  const mat = new THREE.MeshStandardMaterial({ color: new THREE.Color(ink).multiplyScalar(0.5), roughness: 0.7 });
  m.sides.set(ink, mat);
  return mat;
}

function lineMaterial(opts) {
  const mat = new LineMaterial(opts);
  mat.resolution.copy(m.size);
  m.lineMats.push(mat);
  return mat;
}

/** A counter: the gang's colour as a flag on the left, its logo on the right. Drawn once per gang. */
function emblemTexture(owner, ink) {
  if (m.emblems.has(owner)) return m.emblems.get(owner);
  const c = document.createElement('canvas');
  c.width = 160; c.height = 100;
  const g = c.getContext('2d');
  const lit = '#' + new THREE.Color(ink).lerp(new THREE.Color(PAPER), 0.25).getHexString();
  const draw = (img) => {
    g.clearRect(0, 0, 160, 100);
    g.fillStyle = '#0f0e0d';
    g.fillRect(0, 0, 160, 100);
    g.fillStyle = lit;
    g.fillRect(7, 7, 50, 86);
    g.fillStyle = 'rgba(15, 14, 13, 0.25)';
    for (let y = 13; y < 93; y += 12) g.fillRect(7, y, 50, 4);
    if (img) g.drawImage(img, 66, 9, 84, 84);
    g.lineWidth = 4;
    g.strokeStyle = lit;
    g.strokeRect(2, 2, 156, 96);
  };
  draw(null);
  const tex = new THREE.CanvasTexture(c);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 4;
  const img = new Image();
  img.onload = () => { draw(img); tex.needsUpdate = true; };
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

function fly(target, pos, ms = 1100) {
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
  const token = new THREE.Sprite(new THREE.SpriteMaterial({ map: emblemTexture(from.owner || 'table', ink), depthTest: false }));
  token.scale.set(11 * COUNTER, 11, 1);
  token.renderOrder = 5;
  const group = new THREE.Group();
  group.add(tube, head, target, token);
  return { group, tex, target, token, curve, phase: Math.random() };
}

function outline(shapes, material, abbr) {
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
  const o = new LineSegments2(new LineSegmentsGeometry().setPositions(pos), material);
  o.renderOrder = 1;
  return o;
}

export function mount(container, statesJson, citiesJson, onPick, onHover) {
  try {
    const states = JSON.parse(statesJson);
    const cities = JSON.parse(citiesJson);

    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false });
    // Past 1.25 the board looks the same and an integrated GPU drops frames.
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 1.25));
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(BG);
    scene.fog = new THREE.Fog(BG, 1700, 3200);
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFShadowMap;

    const camera = new THREE.PerspectiveCamera(36, 1, 1, 26000);
    camera.position.copy(HOME.pos);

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
      if (m) m.awake = performance.now() + 400;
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
      size: new THREE.Vector2(1, 1), sides: new Map(), emblems: new Map(),
      states: new Map(), cities: new Map(), stateOrder: states.map((s) => s.abbr), cityOrder: cities.map((c) => c.id),
      pickables: [], labels: [], pulses: [], moves: [], flight: null, ready: false,
      hovered: null, player: null, onPick, onHover, born: performance.now(), focus: null, dive: null,
      slips: [], routes: null, crowdGeo: null, mode: 'control', extras: {},
      awake: performance.now() + 4000, drawn: 0, veil: '', veilAt: 0,
    };
    m.enter = document.createElement('button');
    m.enter.type = 'button';
    m.enter.className = 'map-enter';
    m.enter.addEventListener('click', () => m.focus && onPick('enter', m.focus));
    container.appendChild(m.enter);
    m.wipe = document.createElement('div');
    m.wipe.className = 'ink-wipe';
    container.appendChild(m.wipe);
    m.edge = lineMaterial({ color: EDGE, linewidth: 1, transparent: true, opacity: 0.5 });
    m.edgeHot = lineMaterial({ color: GOLD, linewidth: 3.2 });
    m.turf = makeTurf(states, cities.map((c) => ({ ...c })));
    const blank = turfTexture(canvasTexture(1, 1, (g) => { g.fillStyle = '#555'; g.fillRect(0, 0, 1, 1); }).image);
    m.turfUniforms = {
      uOld: { value: blank }, uCenter: { value: new THREE.Vector2() }, uRadius: { value: 1e5 }, uMute: { value: 0 },
    };
    m.top = topMaterial(blank);
    // The real relief under the gangs' colours, painted in once it arrives.
    // Relief and fonts land close together; the board is painted once for both.
    const repaint = () => { m.turfSig = null; if (m.last) update(...m.last.slice(0, 3), false); };
    const relief = new Image();
    const reliefIn = new Promise((done) => { relief.onerror = done; relief.onload = () => {
      const c = document.createElement('canvas');
      c.width = m.turf.W; c.height = m.turf.H;
      const g = c.getContext('2d', { willReadFrequently: true });
      g.drawImage(relief, 0, 0, c.width, c.height);
      m.turf.setRelief(g.getImageData(0, 0, c.width, c.height).data);
      done();
    }; });
    relief.src = '/atlas/us-relief.webp';
    // Names are written in the page's fonts.
    Promise.all([reliefIn, document.fonts?.ready]).then(repaint);

    const svg = '<svg xmlns="http://www.w3.org/2000/svg">' +
      states.map((s) => `<path id="${s.abbr}" d="${s.d}"/>`).join('') + '</svg>';
    const parsed = new SVGLoader().parse(svg);
    const still = reduced();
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
      const mesh = new THREE.Mesh(geo, [m.top, sideMaterial('#555555')]);
      mesh.scale.y = still ? 6 : 0.05;
      mesh.userData = { kind: 'state', id: abbr };
      mesh.castShadow = mesh.receiveShadow = true;
      const line = outline(shapes, m.edge, abbr);
      mesh.add(line);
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
      m.states.set(abbr, { mesh, line, ink: '', center, size, height: FLAT, lift: 0, key: '', flash, hit: 0, riseAt });
      m.pickables.push(mesh);
    }

    const headGeo = new THREE.SphereGeometry(2.2, 16, 12);
    const poleGeo = new THREE.CylinderGeometry(0.55, 0.55, 1, 6);
    poleGeo.translate(0, 0.5, 0);
    const poleMat = new THREE.MeshBasicMaterial({ color: EDGE, transparent: true, opacity: 0.7 });
    for (const c of cities) {
      // Keep the board point for the turf texture; the pin goes to the city's place on the globe.
      c.bx = c.x;
      c.by = c.y;
      const [wx, wz] = c.lat != null ? project(c.lon, c.lat) : boardToWorld(c.x, c.y, c.state);
      c.x = wx + CX;
      c.y = wz + CZ;
      const group = new THREE.Group();
      const head = new THREE.Mesh(headGeo, new THREE.MeshStandardMaterial({ color: PAPER, roughness: 0.35, metalness: 0.2 }));
      head.position.y = 2;
      head.castShadow = true;
      head.userData = { kind: 'city', id: c.id };
      const worth = Math.min(c.income, 4800) / 4800;
      const size = 13 + worth * 15;
      const tall = 4 + worth * 6;
      const pole = new THREE.Mesh(poleGeo, poleMat);
      pole.scale.y = tall;
      const emblem = new THREE.Sprite(new THREE.SpriteMaterial({ map: emblemTexture('table', '#555555'), alphaTest: 0.5 }));
      emblem.scale.set(size * COUNTER, size, 1);
      emblem.position.y = tall + size / 2;
      emblem.userData = { kind: 'city', id: c.id };
      group.add(pole, head, emblem);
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
      scene.add(group);
      m.cities.set(c.id, {
        ...c, group, head, emblem, size, tall, crowd, crowdCount: 0, halo, coin, watch, contest,
        owner: '', heat: 0, phase: Math.random() * 6.3,
      });
      m.pickables.push(head, emblem);

      const label = document.createElement('div');
      label.className = 'map-label' + (c.big ? ' big' : '');
      label.textContent = c.name;
      label.dataset.money = money(c.income);
      container.appendChild(label);
      m.labels.push({ el: label, id: c.id, shown: false, x: 0, y: 0 });
    }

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
    renderer.domElement.addEventListener('pointerdown', (e) => { down = [e.clientX, e.clientY]; });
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
    };
    new ResizeObserver(resize).observe(container);
    resize();
    camera.position.copy(homePos());

    const timer = new THREE.Timer();
    timer.connect(document);
    const v = new THREE.Vector3();
    // A GPU that cannot keep up gets fewer pixels rather than a stuttering map.
    const pace = { frames: 0, spent: 0, low: false };
    renderer.setAnimationLoop(() => {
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
            pace.low = true;
            renderer.setPixelRatio(1);
            resize();
          }
          pace.frames = 0;
          pace.spent = 0;
        }
      }
      const k = 1 - Math.exp(-dt * 9);
      const now = performance.now();
      if (m.dive?.shown) {
        drawDive(now, dt);
        return;
      }

      let moving = false;
      for (const st of m.states.values()) {
        const since = (now - st.hit) / 2400;
        const punch = since < 1 ? Math.sin(since * Math.PI * 3) * (1 - since) * 0.9 : 0;
        const target = now < st.riseAt ? 0.05 : st.height * (1 + punch);
        if (Math.abs(target - st.mesh.scale.y) + Math.abs(st.lift - st.mesh.position.y) > 0.02) moving = true;
        st.mesh.scale.y += (target - st.mesh.scale.y) * (since < 1 ? 0.5 : k);
        st.mesh.position.y += (st.lift - st.mesh.position.y) * k;
        st.flash.visible = since < 1;
        if (st.flash.visible) st.flash.material.opacity = 0.85 * (1 - since);
      }

      if (moving) m.awake = Math.max(m.awake, now + 100);
      if (now < m.awake) renderer.shadowMap.needsUpdate = true;

      const beat = still ? 0.4 : (now % 1400) / 1400;
      for (const c of m.cities.values()) {
        const st = m.states.get(c.state);
        c.group.position.set(c.x - CX, st ? st.mesh.scale.y + st.mesh.position.y : 6, c.y - CZ);
        const since = (now - (c.hit ?? 0)) / 900;
        const pop = since < 1 ? 1 + Math.sin(since * Math.PI) * 1.6 : 1;
        c.head.scale.setScalar(pop);
        const flip = (now - (c.flip ?? 0)) / 800;
        if (c.next && flip >= 0.5) {
          c.emblem.material.map = c.next;
          c.next = null;
        }
        const size = c.size * (c.hover ? 1.25 : 1) * (since < 1 ? 1 + Math.sin(since * Math.PI) * 0.4 : 1);
        c.emblem.scale.set(size * COUNTER * (flip < 1 ? Math.abs(Math.cos(flip * Math.PI)) : 1), size, 1);
        c.emblem.position.y = c.tall + size / 2 + (still ? 0 : Math.sin(now / 900 + c.phase) * 0.8);
      }

      if (m.routes) {
        for (const r of m.routes.trucks) {
          const t = ((still ? 0 : now / r.ms) + r.phase) % 2;
          const u = t < 1 ? t : 2 - t;
          r.curve.getPointAt(u, r.truck.position);
          r.curve.getTangentAt(u, v);
          r.truck.rotation.y = Math.atan2(v.x, v.z) + (t < 1 ? 0 : Math.PI);
        }
      }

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

      if (m.flight) {
        const f = m.flight;
        const t = easeOut((now - f.start) / f.ms);
        camera.position.lerpVectors(f.from.pos, f.to.pos, t);
        controls.target.lerpVectors(f.from.target, f.to.target, t);
        if (t >= 1) m.flight = null;
      }
      controls.update();
      drawGlobe(now);

      const w = container.clientWidth;
      const h = container.clientHeight;
      const zoomedIn = camera.position.distanceTo(controls.target) < 650;
      const placed = [];
      const yours = m.player?.id;
      const labelsFor = `${yours} ${m.mode} ${document.fonts?.status}`;
      if (m.labelsFor !== labelsFor) {
        m.labelsFor = labelsFor;
        // Their width follows the font and what each map mode writes beside the name.
        for (const l of m.labels) l.w = 0;
        const weight = (l) => (l.id === yours ? 2 : m.cities.get(l.id).big ? 1 : 0);
        m.labels.sort((a, b) => weight(b) - weight(a));
      }
      for (const l of m.labels) {
        const c = m.cities.get(l.id);
        v.copy(c.group.position);
        v.y += c.tall + c.size + 3;
        v.project(camera);
        const show = v.z < 1 && (c.big || zoomedIn || m.player?.id === l.id || (m.mode === 'pressure' && c.probe));
        if (show !== l.shown) {
          l.el.style.display = show ? 'block' : 'none';
          l.shown = show;
        }
        if (show) {
          const x = Math.round((v.x * 0.5 + 0.5) * w);
          const y = Math.round((-v.y * 0.5 + 0.5) * h);
          if (x !== l.x || y !== l.y) {
            l.el.style.transform = `translate(${x}px, ${y}px) translate(-50%, -100%)`;
            l.x = x; l.y = y;
          }
          labelFits(l, x, y, placed);
        }
      }

      m.slips = m.slips.filter((sl) => {
        if (now - sl.born > 9000) { sl.el.remove(); return false; }
        const c = m.cities.get(sl.id);
        v.copy(c.group.position);
        v.y += c.tall + c.size + 6;
        v.project(camera);
        sl.el.style.transform = `translate(${Math.round((v.x * 0.5 + 0.5) * w)}px, ${Math.round((-v.y * 0.5 + 0.5) * h)}px) translate(-50%, -100%) rotate(${sl.tilt}deg)`;
        return true;
      });

      const focus = m.focus && m.cities.get(m.focus);
      if (focus && !m.flight) {
        v.copy(focus.group.position);
        v.project(camera);
        const at = `translate(${Math.round((v.x * 0.5 + 0.5) * w)}px, ${Math.round((-v.y * 0.5 + 0.5) * h) + 14}px) translate(-50%, 0)`;
        if (at !== m.enterAt) {
          m.enter.style.transform = at;
          m.enter.style.display = 'block';
          m.enterAt = at;
        }
      } else if (m.enterAt) {
        m.enter.style.display = 'none';
        m.enterAt = null;
      }

      renderer.render(scene, camera);
    });

    // The world around America, in the same scene: loaded after the board so the board comes first.
    m.globe = { labels: null, names: [], tags: [], out: false, selected: '' };
    buildAtlas({ lang: 'en', small: Math.min(innerWidth, innerHeight) < 700, proj: PROJ }).then((atlas) => {
      if (!m) { atlas.dispose(); return; }
      m.atlas = atlas;
      scene.add(atlas.group);
      makeGlobeLabels();
    });

    window.__ctcRenderer = renderer;
    return true;
  } catch (err) {
    console.error('3D map failed to start', err);
    return false;
  }
}

/** What covers the map right now: a scene hides it whole, a dialog dims it. */
const HIDES = '.scene';
const DIMS = '.stage, .langpick, .paper-backdrop, .recap-wash, .celebrate.big, .life-backdrop, .lives-backdrop';

/** Milliseconds to leave between two frames: none while the board is in use, long when nobody sees it. */
function restFor(now) {
  if (now - m.veilAt > 200) {
    m.veilAt = now;
    m.veil = document.querySelector(HIDES) ? 'full' : document.querySelector(DIMS) ? 'dim' : '';
  }
  if (now < m.awake || m.flight || m.spread || m.pulses.length || m.slips.length) return 0;
  if (m.veil === 'full') return 1000;
  if (m.veil === 'dim') return 125;
  return m.dive ? 0 : 33;
}

/** Full speed for a moment: something on the board is changing. */
function wake(ms = 1500) {
  if (m) m.awake = Math.max(m.awake, performance.now() + ms);
}

function setHovered(abbr) {
  if (!m || m.hovered === abbr) return;
  wake(600);
  if (m.hovered) {
    const old = m.states.get(m.hovered);
    old.lift = 0;
    old.line.material = m.edge;
  }
  m.hovered = abbr;
  const st = abbr && m.states.get(abbr);
  if (st) {
    st.lift = 2;
    st.line.material = m.edgeHot;
  }
}

/**
 * City names that would cover a more important one step back: the player's city first, then the
 * big ones, then the rest. `rects` holds the names already placed this frame.
 */
function labelFits(l, x, y, rects) {
  if (!l.w) { l.w = l.el.offsetWidth; l.h = l.el.offsetHeight; }
  // A name already on screen gives way a little later, so it does not flicker at the limit.
  const slack = l.faded ? 6 : 2;
  const a = [x - l.w / 2 - slack, y - l.h - slack, x + l.w / 2 + slack, y + slack];
  const free = rects.every((b) => a[2] <= b[0] || a[0] >= b[2] || a[3] <= b[1] || a[1] >= b[3]);
  if (free) rects.push(a);
  if (!!l.faded === free) {
    l.faded = !free;
    l.el.style.visibility = free ? '' : 'hidden';
  }
}

/** states: [{abbr, owner, ink, pattern}], cities: [{id, owner, ink, pattern, heat}], moves: [{from, to, ink}] */
export function update(statesJson, citiesJson, movesJson, animate = true) {
  if (!m) return;
  wake();
  m.last = [statesJson, citiesJson, movesJson];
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
    st.mesh.material[1] = sideMaterial(m.mode === 'control' ? s.ink : MUTED);
  }
  const pins = new Map(JSON.parse(citiesJson).map((c) => [c.id, c]));
  let flipped = null;
  for (const c of pins.values()) {
    const pin = m.cities.get(c.id);
    if (!pin) continue;
    const tex = emblemTexture(c.owner, c.ink);
    if (pin.owner && pin.owner !== c.owner) {
      flipped ??= pin;
      if (live) {
        pin.hit = now;
        pin.flip = now;
        pin.next = tex;
        pulse(c.id, 'Bad');
      } else {
        pin.emblem.material.map = tex;
      }
    } else if (!pin.owner) {
      pin.emblem.material.map = tex;
    }
    pin.owner = c.owner;
    pin.ink = c.ink;
    pin.heat = c.heat;
    m.labels.find((l) => l.id === c.id).el.dataset.heat = c.heat > 0 ? `🔥 ${c.heat}` : '';
    setCrowd(pin, c.crowd ?? 0);
    pin.head.material.color.set(c.ink);
  }
  const moveList = JSON.parse(movesJson);
  const fronts = moveList.filter((mv) => mv.power && mv.holder && mv.power !== mv.holder).map((mv) => [mv.power, mv.holder]);
  const turfKey = m.cityOrder.map((id) => pins.get(id)?.owner + (pins.get(id)?.name ?? '')).join() + '/' +
    m.stateOrder.map((a) => states.get(a)?.owner).join() + '/' + fronts.join();
  if (turfKey !== m.turfSig) {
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

/** The player's own counter, red, with the crew's size: drawn on a canvas, redrawn when it changes. */
function playerTexture(label, crew) {
  return canvasTexture(180, 110, (g) => {
    g.fillStyle = '#0f0e0d';
    g.fillRect(0, 0, 180, 110);
    g.fillStyle = '#e0261d';
    g.fillRect(6, 6, 168, 98);
    g.strokeStyle = '#f6f1e3';
    g.lineWidth = 3;
    g.strokeRect(12, 12, 156, 86);
    g.fillStyle = '#f6f1e3';
    g.textBaseline = 'middle';
    g.font = '900 30px "Libre Franklin", sans-serif';
    g.fillText(label, 22, 38);
    g.font = '900 46px "Playfair Display", serif';
    g.textAlign = 'right';
    g.fillText(String(crew), 158, 68);
    // A small figure for "people", so the number reads as the crew without words.
    g.beginPath(); g.arc(34, 70, 7, 0, Math.PI * 2); g.fill();
    g.fillRect(25, 79, 18, 12);
  });
}

export function setPlayer(cityId, crew = 1, label = 'YOU') {
  if (!m) return;
  const key = `${cityId}|${crew}|${label}`;
  if (m.player?.key === key) return;
  if (m.player) {
    m.scene.remove(m.player.group);
    m.player.counter.material.map.dispose();
    dispose(m.player.group);
    m.labels.forEach((l) => l.el.classList.remove('mine'));
    m.player = null;
  }
  if (!cityId || !m.cities.has(cityId)) return;
  const group = new THREE.Group();
  const counter = new THREE.Sprite(new THREE.SpriteMaterial({ map: playerTexture(label, crew), depthTest: false }));
  counter.scale.set(26, 15.9, 1);
  counter.position.set(-24, 22, 0);
  counter.renderOrder = 6;
  const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.8, 0.8, 22, 8), new THREE.MeshBasicMaterial({ color: RED }));
  stem.position.set(-11, 8, 0);
  stem.rotation.z = 0.95;
  const glow = makeGlow(RED, 26);
  glow.position.y = 2;
  const ring = makeRing(RED);
  ring.position.y = 0.6;
  group.add(glow, stem, counter, ring);
  m.scene.add(group);
  m.player = { id: cityId, key, group, ring, counter };
  wake();
  m.labels.forEach((l) => l.el.classList.toggle('mine', l.id === cityId));
}

export function flyToCity(cityId) {
  if (!m || !m.cities.has(cityId)) return;
  m.focus = cityId;
  m.enter.textContent = (m.enterLabel ?? 'Enter {city} ▸').replace('{city}', m.cities.get(cityId).name);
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
  setHovered(null);
  m.focus = null;
  fly(HOME.target.clone(), homePos());
}

/** tone: Good | Bad | Plain */
export function pulse(cityId, tone) {
  if (!m || !m.cities.has(cityId)) return;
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
  d.controls.update();
  const w = m.container.clientWidth;
  const h = m.container.clientHeight;
  const v = new THREE.Vector3();
  for (const p of d.pins) {
    v.copy(p.pos).project(d.camera);
    const show = v.z < 1;
    p.el.style.display = show ? 'flex' : 'none';
    if (show) {
      p.el.style.transform = `translate(${Math.round((v.x * 0.5 + 0.5) * w)}px, ${Math.round((-v.y * 0.5 + 0.5) * h)}px) translate(-50%, -100%)`;
    }
  }
  m.renderer.render(d.city.scene, d.camera);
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

/** data: see dive.js. Flies in, wipes to the city at night. */
export async function enterCity(json) {
  if (!m || m.dive) return;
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
  camera.position.set(300, 250, 330).multiplyScalar(narrow);
  const controls = new OrbitControls(camera, m.renderer.domElement);
  controls.enableDamping = true;
  controls.autoRotate = !reduced();
  controls.autoRotateSpeed = 0.5;
  controls.minDistance = 110;
  controls.maxDistance = 720 * narrow;
  controls.maxPolarAngle = 1.3;
  controls.screenSpacePanning = false;
  controls.enabled = false;
  controls.addEventListener('start', () => { controls.autoRotate = false; });
  m.dive = { camera, controls, shown: false, pins: [], city: null };
  await wipe(true, data.name, data.kicker);
  m.dive.city = buildCity(data, emblemTexture);
  m.dive.city.scene.fog.near *= narrow;
  m.dive.city.scene.fog.far *= narrow;
  m.dive.pins = m.dive.city.places.map((p) => {
    const el = document.createElement('button');
    el.type = 'button';
    el.className = 'place-pin place-' + p.id;
    el.innerHTML = '<i></i>';
    const t = document.createElement('span');
    t.textContent = p.label;
    el.appendChild(t);
    el.addEventListener('click', () => m.onPick('place', p.id));
    m.container.appendChild(el);
    return { ...p, el };
  });
  for (const c of m.dive.city.corners) {
    const el = document.createElement('button');
    el.type = 'button';
    el.innerHTML = '<i></i><span></span>';
    el.addEventListener('click', () => m.onPick('corner', c.id));
    m.container.appendChild(el);
    m.dive.pins.push({ id: c.id, pos: c.pos, el, corner: true });
  }
  styleCornerPins();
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
  const d = m.dive;
  m.wipeAt = null;
  await wipe(true);
  for (const p of d.pins) p.el.remove();
  d.controls.dispose();
  d.city.dispose();
  m.dive = null;
  m.controls.enabled = true;
  m.container.classList.remove('diving');
  m.onPick('dive', '');
  await wipe(false);
  m.wipe.style.display = 'none';
}

/** Who holds each named corner changed: recolour the pads and the pins. */
export function setCorners(json) {
  if (!m?.dive?.city) return;
  m.dive.city.setCorners(JSON.parse(json));
  styleCornerPins();
}

function styleCornerPins() {
  for (const p of m.dive.pins) {
    if (!p.corner) continue;
    const c = m.dive.city.corners.find((x) => x.id === p.id);
    if (!c) continue;
    p.el.className = 'corner-pin holder-' + c.holder + (c.contested ? ' contested' : '');
    p.el.setAttribute('aria-label', c.label);
    p.el.querySelector('span').textContent = c.label;
    p.el.querySelector('span').dataset.take = c.take ? money(c.take) : '';
  }
}

export function setEnterLabel(text) {
  if (m) m.enterLabel = text;
}

const TRUCK_REACH = 230;

/** Every city sends trucks to its nearest sister city held by the same gang. */
function buildRoutes() {
  if (m.routes) {
    m.scene.remove(m.routes.group);
    dispose(m.routes.group);
  }
  const group = new THREE.Group();
  const trucks = [];
  const seen = new Set();
  const list = [...m.cities.values()];
  const truckGeo = new THREE.BoxGeometry(2.2, 1.8, 4.6);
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
    const road = new THREE.Line(
      new THREE.BufferGeometry().setFromPoints(curve.getPoints(32)),
      new THREE.LineDashedMaterial({ color: lit, dashSize: 4, gapSize: 3, transparent: true, opacity: 0.75 }),
    );
    road.computeLineDistances();
    const truck = new THREE.Mesh(truckGeo, new THREE.MeshBasicMaterial({ color: lit }));
    const lamp = makeGlow(0xfff2d0, 7);
    lamp.position.z = 3;
    truck.add(lamp);
    group.add(road, truck);
    trucks.push({ truck, curve, ms: 2600 + bd * 40, phase: Math.random() * 2 });
  }
  m.scene.add(group);
  m.routes = { group, trucks };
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
  if (!m || !m.cities.has(cityId)) return;
  const el = document.createElement('div');
  el.className = 'map-slip ' + (tone === 'Bad' ? 'bad' : tone === 'Good' ? 'good' : 'plain');
  el.textContent = text;
  m.container.appendChild(el);
  m.slips.push({ el, id: cityId, born: performance.now(), tilt: Math.random() * 6 - 3 });
}

/**
 * The information mode. control: who holds what. pressure: police heat, announced moves (known)
 * and rivals that could move (unknown). money: what cities are worth and the routes between them.
 * extras: {home, threat, watch: [city ids]}. The camera and the selection stay where they are.
 */
export function setMode(mode, extrasJson) {
  if (!m) return;
  m.mode = MODES.includes(mode) ? mode : 'control';
  try { m.extras = JSON.parse(extrasJson || '{}'); } catch { m.extras = {}; }
  applyMode();
}

function applyMode() {
  const mode = m.mode;
  for (const k of MODES) m.container.classList.toggle('mode-' + k, k === mode);
  for (const st of m.states.values()) {
    if (st.ink) st.mesh.material[1] = sideMaterial(mode === 'control' ? st.ink : MUTED);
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
    const label = m.labels.find((l) => l.id === c.id)?.el;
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
    for (const o of m.routes.group.children) {
      if (o.isLine) o.material.opacity = mode === 'money' ? 1 : 0.75;
    }
  }
  m.dive?.city?.setMode?.(mode);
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
    const t = { el, pos };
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
    return { ...n, el, shown: false, w: 0 };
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
  if (!c) { t.el.style.display = 'none'; return; }
  const at = a.centre(g.selected);
  t.pos.copy(at.pos);
  t.el.innerHTML = '';
  const b = document.createElement('b');
  b.textContent = a.name(c);
  const s = document.createElement('span');
  s.textContent = g.labels?.soon ?? 'Coming soon';
  t.el.append(b, s);
  t.el.style.display = 'flex';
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

/** Every frame: the fog drifts, country names come and go with the zoom, the world mode follows the camera. */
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
  }
  const cw = m.container.clientWidth;
  const ch = m.container.clientHeight;
  const v = new THREE.Vector3();
  for (const t of g.tags) {
    const wanted = t === g.playable ? out : t === g.pickTag ? !!g.selected : false;
    if (!wanted) {
      if (t.el.style.display !== 'none') t.el.style.display = 'none';
      continue;
    }
    v.copy(t.pos).project(m.camera);
    const at = `translate(${Math.round((v.x * 0.5 + 0.5) * cw)}px, ${Math.round((-v.y * 0.5 + 0.5) * ch)}px) translate(-50%, -100%)`;
    const vis = v.z < 1 ? 'visible' : 'hidden';
    if (t.el.style.display !== 'flex') t.el.style.display = 'flex';
    if (t.el.style.visibility !== vis) t.el.style.visibility = vis;
    if (at !== t.at) { t.el.style.transform = at; t.at = at; }
  }
  // Big countries are named from afar, small ones only up close; a name that would overlap one
  // already placed waits for a closer look.
  const reach = [0, 9000, 9000, 5200, 3800, 2700];
  const placed = [];
  for (const n of g.names) {
    let show = dist < reach[Math.min(n.rank, 5)] && n.id !== g.selected;
    let x = 0;
    let y = 0;
    if (show) {
      v.copy(n.pos).project(m.camera);
      show = v.z < 1 && Math.abs(v.x) < 1.1 && Math.abs(v.y) < 1.1;
      x = (v.x * 0.5 + 0.5) * cw;
      y = (-v.y * 0.5 + 0.5) * ch;
    }
    if (show) {
      if (!n.w) {
        n.el.style.display = 'block';
        n.w = n.el.offsetWidth + 8;
        n.h = n.el.offsetHeight + 6;
        if (!n.shown) n.el.style.display = 'none';
      }
      const r = [x - n.w / 2, y - n.h / 2, x + n.w / 2, y + n.h / 2];
      show = !placed.some((q) => r[0] < q[2] && r[2] > q[0] && r[1] < q[3] && r[3] > q[1]);
      if (show) {
        placed.push(r);
        // Only touch the page when the name moved: a still map costs no layout.
        const at = `translate(${Math.round(x)}px, ${Math.round(y)}px) translate(-50%, -50%)`;
        if (at !== n.at) { n.el.style.transform = at; n.at = at; }
      }
    }
    if (show !== n.shown) {
      n.el.style.display = show ? 'block' : 'none';
      n.shown = show;
    }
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
  for (const r of routes) {
    const pos = [];
    for (let i = 0; i + 1 < r.cities.length; i++) {
      const a = at(r.cities[i]);
      const b = at(r.cities[i + 1]);
      if (!a || !b) continue;
      if (r.kind === 'rail') { a.y += 0.6; b.y += 0.6; a.x += 1.6; b.x += 1.6; }
      pos.push(a.x, a.y, a.z, b.x, b.y, b.z);
    }
    if (!pos.length) continue;
    const mats = r.kind === 'road' ? [road, lane] : [rail, ties];
    for (const mat of mats) {
      const line = new LineSegments2(new LineSegmentsGeometry().setPositions(pos), mat);
      if (mat.dashed) line.computeLineDistances();
      line.renderOrder = 1;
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
  m.scene.add(group);
  m.corridors = group;
}
