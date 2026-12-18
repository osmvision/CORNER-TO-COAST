import * as THREE from 'three';
import { SVGLoader } from 'three/addons/loaders/SVGLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

const PAPER = 0xf6f1e3;
const PAPER_SHADE = 0xe9e0c8;
const INK = 0x121110;
const RED = 0xc8201a;
const CX = 487.5;
const CZ = 305;
const HOME = { pos: new THREE.Vector3(0, 760, 700), target: new THREE.Vector3(0, 0, 40) };

let m = null;

function patternTexture(ink, pattern) {
  const c = document.createElement('canvas');
  c.width = c.height = 32;
  const g = c.getContext('2d');
  g.fillStyle = ink;
  g.fillRect(0, 0, 32, 32);
  g.strokeStyle = g.fillStyle = 'rgba(246,241,227,0.38)';
  g.lineWidth = 4;
  if (pattern === 'Lines' || pattern === 'Cross') {
    g.beginPath();
    g.moveTo(-8, 40); g.lineTo(40, -8);
    g.moveTo(-24, 24); g.lineTo(24, -24);
    g.moveTo(8, 56); g.lineTo(56, 8);
    if (pattern === 'Cross') {
      g.moveTo(-8, -8); g.lineTo(40, 40);
      g.moveTo(-24, 8); g.lineTo(24, 56);
      g.moveTo(8, -24); g.lineTo(56, 24);
    }
    g.stroke();
  } else if (pattern === 'Dots') {
    for (const [x, y] of [[8, 8], [24, 24], [24, 8], [8, 24]]) {
      g.beginPath(); g.arc(x, y, 4, 0, Math.PI * 2); g.fill();
    }
  }
  const t = new THREE.CanvasTexture(c);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(1 / 7, 1 / 7);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 4;
  return t;
}

function materialsFor(ink, pattern) {
  const key = ink + pattern;
  if (!m.materials.has(key)) {
    const side = new THREE.Color(ink).multiplyScalar(0.55);
    m.materials.set(key, [
      new THREE.MeshStandardMaterial({ map: patternTexture(ink, pattern), roughness: 0.85 }),
      new THREE.MeshStandardMaterial({ color: side, roughness: 0.9 }),
    ]);
  }
  return m.materials.get(key);
}

const easeOut = (t) => (t >= 1 ? 1 : 1 - Math.pow(2, -10 * t));

function fly(target, pos, ms = 1100) {
  m.flight = {
    from: { pos: m.camera.position.clone(), target: m.controls.target.clone() },
    to: { pos, target },
    start: performance.now(),
    ms,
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
  const h = st ? st.mesh.scale.y : 8;
  return new THREE.Vector3(c.x - CX, h, c.y - CZ);
}

let ringGeo = null;
let dashTex = null;

function dispose(obj) {
  obj.traverse((o) => {
    if (o.geometry && o.geometry !== ringGeo) o.geometry.dispose();
    if (o.material) o.material.dispose();
  });
}

function dashTexture() {
  if (dashTex) return dashTex;
  const c = document.createElement('canvas');
  c.width = 64; c.height = 4;
  const g = c.getContext('2d');
  g.fillStyle = '#fff';
  g.fillRect(0, 0, 38, 4);
  dashTex = new THREE.CanvasTexture(c);
  dashTex.wrapS = THREE.RepeatWrapping;
  return dashTex;
}

function makeArc(from, to, ink) {
  const a = cityWorld(from).setY(cityWorld(from).y + 10);
  const b = cityWorld(to).setY(cityWorld(to).y + 6);
  const len = a.distanceTo(b);
  const mid = a.clone().lerp(b, 0.5).setY(Math.max(a.y, b.y) + 18 + len * 0.35);
  const curve = new THREE.QuadraticBezierCurve3(a, mid, b);
  const tex = dashTexture().clone();
  tex.repeat.set(Math.max(2, len / 9), 1);
  const mat = new THREE.MeshBasicMaterial({ color: ink, map: tex, transparent: true, alphaTest: 0.5 });
  const tube = new THREE.Mesh(new THREE.TubeGeometry(curve, 48, 2.2, 6, false), mat);
  const head = new THREE.Mesh(
    new THREE.ConeGeometry(5.5, 13, 12),
    new THREE.MeshBasicMaterial({ color: ink }),
  );
  head.position.copy(b);
  head.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), curve.getTangent(1).normalize());
  head.position.addScaledVector(curve.getTangent(1).normalize(), -5);
  const target = makeRing(new THREE.Color(ink));
  target.material = target.material.clone();
  target.position.copy(cityWorld(to)).setY(cityWorld(to).y + 0.9);
  const group = new THREE.Group();
  group.add(tube, head, target);
  return { group, tex, target };
}

function makeRing(color) {
  ringGeo ??= new THREE.RingGeometry(4, 6, 40);
  const ring = new THREE.Mesh(
    ringGeo,
    new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.9, side: THREE.DoubleSide, depthWrite: false }),
  );
  ring.rotation.x = -Math.PI / 2;
  return ring;
}

export function mount(container, statesJson, citiesJson, onPick, onHover) {
  try {
    const states = JSON.parse(statesJson);
    const cities = JSON.parse(citiesJson);

    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 1.5));
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFShadowMap;
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(PAPER);
    scene.fog = new THREE.Fog(PAPER, 1400, 2600);

    const camera = new THREE.PerspectiveCamera(36, 1, 1, 6000);
    camera.position.copy(HOME.pos);

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.target.copy(HOME.target);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;
    controls.minDistance = 120;
    controls.maxDistance = 2400;
    controls.minPolarAngle = 0.15;
    controls.maxPolarAngle = 1.2;
    controls.minAzimuthAngle = -0.7;
    controls.maxAzimuthAngle = 0.7;
    controls.screenSpacePanning = false;

    scene.add(new THREE.HemisphereLight(0xffffff, 0x9c917a, 1.9));
    const sun = new THREE.DirectionalLight(0xffffff, 2.4);
    sun.position.set(-320, 700, 380);
    sun.castShadow = true;
    sun.shadow.mapSize.set(2048, 2048);
    Object.assign(sun.shadow.camera, { left: -620, right: 620, top: 420, bottom: -420, near: 10, far: 2000 });
    sun.shadow.bias = -0.0008;
    scene.add(sun);

    const ground = new THREE.Mesh(
      new THREE.PlaneGeometry(5000, 5000),
      new THREE.MeshStandardMaterial({ color: PAPER_SHADE, roughness: 1 }),
    );
    ground.rotation.x = -Math.PI / 2;
    ground.receiveShadow = true;
    scene.add(ground);

    m = {
      container, renderer, scene, camera, controls,
      states: new Map(), cities: new Map(), materials: new Map(),
      pickables: [], labels: [], pulses: [], moves: [], flight: null, ready: false,
      hovered: null, player: null, onPick, onHover,
    };

    const svg = '<svg xmlns="http://www.w3.org/2000/svg">' +
      states.map((s) => `<path id="${s.abbr}" d="${s.d}"/>`).join('') + '</svg>';
    const parsed = new SVGLoader().parse(svg);
    for (const path of parsed.paths) {
      const abbr = path.userData.node.id;
      const geo = new THREE.ExtrudeGeometry(path.toShapes(), {
        depth: 1, bevelEnabled: false, curveSegments: 2,
      });
      geo.rotateX(Math.PI / 2);
      geo.translate(-CX, 1, -CZ);
      geo.computeBoundingBox();
      const mesh = new THREE.Mesh(geo, materialsFor('#888888', 'Solid'));
      mesh.scale.y = 6;
      mesh.castShadow = true;
      mesh.receiveShadow = true;
      mesh.userData = { kind: 'state', id: abbr };
      scene.add(mesh);
      const bb = geo.boundingBox;
      const center = new THREE.Vector3((bb.min.x + bb.max.x) / 2, 0, (bb.min.z + bb.max.z) / 2);
      const size = Math.max(bb.max.x - bb.min.x, bb.max.z - bb.min.z);
      const flash = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({
        color: RED, transparent: true, opacity: 0, depthWrite: false,
        polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2,
      }));
      flash.visible = false;
      flash.renderOrder = 2;
      mesh.add(flash);
      m.states.set(abbr, { mesh, center, size, height: 6, lift: 0, key: '', flash, hit: 0 });
      m.pickables.push(mesh);
    }

    const pinGeo = new THREE.CylinderGeometry(0.9, 0.9, 1, 8);
    pinGeo.translate(0, 0.5, 0);
    const headGeo = new THREE.SphereGeometry(2.4, 16, 12);
    const inkMat = new THREE.MeshStandardMaterial({ color: INK, roughness: 0.6 });
    const paperMat = new THREE.MeshStandardMaterial({ color: PAPER, roughness: 0.5 });
    for (const c of cities) {
      const group = new THREE.Group();
      const stick = new THREE.Mesh(pinGeo, inkMat);
      stick.scale.y = 10;
      const head = new THREE.Mesh(headGeo, paperMat.clone());
      head.position.y = 10;
      head.castShadow = stick.castShadow = true;
      head.userData = { kind: 'city', id: c.id };
      group.add(stick, head);
      scene.add(group);
      m.cities.set(c.id, { ...c, group, head, stick });
      m.pickables.push(head);

      const label = document.createElement('div');
      label.className = 'map-label' + (c.big ? ' big' : '');
      label.textContent = c.name;
      container.appendChild(label);
      m.labels.push({ el: label, id: c.id });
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
      if (e.pointerType !== 'mouse') return;
      const h = hit(e);
      setHovered(h ? h.kind === 'city' ? m.cities.get(h.id).state : h.id : null);
      container.style.cursor = h ? 'pointer' : 'grab';
      onHover(h?.kind ?? '', h?.id ?? '', e.clientX, e.clientY);
    });
    renderer.domElement.addEventListener('pointerleave', () => {
      setHovered(null);
      onHover('', '', 0, 0);
    });
    renderer.domElement.addEventListener('pointerdown', (e) => { down = [e.clientX, e.clientY]; });
    renderer.domElement.addEventListener('pointerup', (e) => {
      if (!down || Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 6) return;
      const h = hit(e);
      if (!h) return;
      if (h.kind === 'state') {
        setHovered(h.id);
        flyToState(h.id);
      } else {
        flyToCity(h.id);
      }
      onHover(h.kind, h.id, e.clientX, e.clientY);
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
    };
    new ResizeObserver(resize).observe(container);
    resize();
    camera.position.copy(homePos());

    const timer = new THREE.Timer();
    timer.connect(document);
    const v = new THREE.Vector3();
    renderer.setAnimationLoop(() => {
      timer.update();
      const dt = Math.min(Math.max(timer.getDelta(), 0), 0.1);
      const k = 1 - Math.exp(-dt * 9);

      const now = performance.now();
      for (const st of m.states.values()) {
        const since = (now - st.hit) / 2400;
        const punch = since < 1 ? Math.sin(since * Math.PI * 3) * (1 - since) * 0.9 : 0;
        st.mesh.scale.y += (st.height * (1 + punch) - st.mesh.scale.y) * (since < 1 ? 0.5 : k);
        st.mesh.position.y += (st.lift - st.mesh.position.y) * k;
        st.flash.visible = since < 1;
        if (st.flash.visible) st.flash.material.opacity = 0.85 * (1 - since);
      }
      for (const c of m.cities.values()) {
        const p = cityWorld(c);
        const st = m.states.get(c.state);
        c.group.position.set(p.x, p.y + (st ? st.mesh.position.y : 0), p.z);
        const since = (now - (c.hit ?? 0)) / 900;
        c.head.scale.setScalar(since < 1 ? 1 + Math.sin(since * Math.PI) * 1.4 : 1);
      }
      const beat = (now % 1400) / 1400;
      for (const mv of m.moves) {
        mv.tex.offset.x = -now / 900;
        mv.target.scale.setScalar(1.2 + beat * 1.8);
        mv.target.material.opacity = 0.9 * (1 - beat);
      }
      if (m.player) {
        const c = m.cities.get(m.player.id);
        if (c) {
          m.player.group.position.copy(c.group.position);
          const t = (performance.now() % 1600) / 1600;
          m.player.ring.scale.setScalar(1 + t * 2.5);
          m.player.ring.material.opacity = 0.8 * (1 - t);
        }
      }
      m.pulses = m.pulses.filter((p) => {
        const t = (performance.now() - p.start) / 1400;
        if (t >= 1) { scene.remove(p.ring); p.ring.material.dispose(); return false; }
        p.ring.scale.setScalar(1 + t * 9);
        p.ring.material.opacity = 0.95 * (1 - t);
        return true;
      });

      if (m.flight) {
        const f = m.flight;
        const t = easeOut((performance.now() - f.start) / f.ms);
        camera.position.lerpVectors(f.from.pos, f.to.pos, t);
        controls.target.lerpVectors(f.from.target, f.to.target, t);
        if (t >= 1) m.flight = null;
      }
      controls.update();

      const w = container.clientWidth;
      const h = container.clientHeight;
      const zoomedIn = camera.position.distanceTo(controls.target) < 650;
      for (const l of m.labels) {
        const c = m.cities.get(l.id);
        v.copy(c.group.position);
        v.y += 16;
        v.project(camera);
        const show = v.z < 1 && (c.big || zoomedIn || m.player?.id === l.id);
        l.el.style.display = show ? 'block' : 'none';
        if (show) {
          l.el.style.transform =
            `translate(${(v.x * 0.5 + 0.5) * w}px, ${(-v.y * 0.5 + 0.5) * h}px) translate(-50%, -100%)`;
        }
      }

      renderer.render(scene, camera);
    });

    window.__ctcRenderer = renderer;
    return true;
  } catch (err) {
    console.error('3D map failed to start', err);
    return false;
  }
}

function setHovered(abbr) {
  if (!m || m.hovered === abbr) return;
  if (m.hovered) m.states.get(m.hovered).lift = 0;
  m.hovered = abbr;
  if (abbr && m.states.has(abbr)) m.states.get(abbr).lift = 5;
}

/** states: [{abbr, ink, pattern, h}], cities: [{id, ink}], moves: [{from, to, ink}] */
export function update(statesJson, citiesJson, movesJson) {
  if (!m) return;
  const now = performance.now();
  for (const s of JSON.parse(statesJson)) {
    const st = m.states.get(s.abbr);
    if (!st) continue;
    const key = s.ink + s.pattern;
    if (m.ready && st.key && st.key !== key) st.hit = now;
    st.key = key;
    st.mesh.material = materialsFor(s.ink, s.pattern);
    st.height = s.h;
  }
  for (const c of JSON.parse(citiesJson)) {
    const pin = m.cities.get(c.id);
    if (!pin) continue;
    if (m.ready && pin.ink && pin.ink !== c.ink) {
      pin.hit = now;
      pulse(c.id, 'Bad');
    }
    pin.ink = c.ink;
    pin.head.material.color.set(c.ink);
  }
  const moves = JSON.parse(movesJson);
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
}

export function setPlayer(cityId) {
  if (!m || m.player?.id === cityId) return;
  if (m.player) {
    m.scene.remove(m.player.group);
    dispose(m.player.group);
    m.labels.forEach((l) => l.el.classList.remove('mine'));
    m.player = null;
  }
  if (!cityId || !m.cities.has(cityId)) return;
  const group = new THREE.Group();
  const red = new THREE.MeshStandardMaterial({ color: RED, roughness: 0.4, emissive: RED, emissiveIntensity: 0.25 });
  const stick = new THREE.Mesh(new THREE.CylinderGeometry(1.2, 1.2, 28, 10), red);
  stick.position.y = 15;
  const head = new THREE.Mesh(new THREE.SphereGeometry(4.6, 20, 14), red);
  head.position.y = 33;
  stick.castShadow = head.castShadow = true;
  const ring = makeRing(RED);
  ring.position.y = 0.6;
  group.add(stick, head, ring);
  m.scene.add(group);
  m.player = { id: cityId, group, ring };
  m.labels.forEach((l) => l.el.classList.toggle('mine', l.id === cityId));
}

export function flyToCity(cityId) {
  if (!m || !m.cities.has(cityId)) return;
  const c = cityWorld(m.cities.get(cityId));
  fly(new THREE.Vector3(c.x, c.y, c.z), framing(c, 150));
}

export function flyToState(abbr) {
  const st = m?.states.get(abbr);
  if (!st) return;
  fly(st.center.clone().setY(st.height), framing(st.center, st.size));
}

export function resetView() {
  if (!m) return;
  setHovered(null);
  fly(HOME.target.clone(), homePos());
}

/** tone: Good | Bad | Plain */
export function pulse(cityId, tone) {
  if (!m || !m.cities.has(cityId)) return;
  const color = tone === 'Bad' ? RED : tone === 'Good' ? 0xd4a22a : INK;
  const ring = makeRing(color);
  const c = m.cities.get(cityId);
  ring.position.copy(c.group.position).setY(c.group.position.y + 0.8);
  m.scene.add(ring);
  m.pulses.push({ ring, start: performance.now() });
}
