// The home view: the player's own streets, the closest look at the one map. The country lies behind
// it, and pinching, the wheel or the buttons go from one to the other and back.
import * as THREE from 'three';
import { initial, neon, tellApart } from '/js/blocks.js';

/** From the closest to the widest. `zoom` walks along it. */
const LEVELS = ['streets', 'city', 'region', 'country'];
// How high the camera looks down on the streets: low enough to see shop windows, not roofs. A wide screen takes the lowest.
const TILTS = [0.74, 0.68, 0.62, 0.56];
const CITY_TILT = 0.92;
/** What stands on the tile of a corner: a flag for the player's own, a plus for one to take, a mark for a fight. */
const MARKS = {
  you: 'M5 2h3v2l6 1 6-2v10l-6 2-6-1v8H5z',
  open: 'M10 4h4v6h6v4h-6v6h-4v-6H4v-4h6z',
  fight: 'M10 3h4l-1 12h-2zM10 17h4v4h-4z',
};
/** How long the traffic keeps moving once nobody touches the map. Then nothing is drawn at all. */
const CALM = 7000;
const EASE = 1600;
/** What must be out of the way before a corner changes hands on the map. */
const COVER = '.hood, .scene, .stage, .celebrate, .life-backdrop, .paper-backdrop, .recap-wash, .act, .play';

const smooth = (t) => t * t * (3 - 2 * t);
const easeOut = (t) => 1 - (1 - t) ** 3;

/**
 * `m` is the map's own state, `api` what it lends: {toScreen, wake, slot, reveal, still, build(data),
 * back(), cityAt(id), near(id), travel(to, ms), region(id), country(), world(), countryDist(), controls(camera),
 * page(kind, id), redraw()}.
 */
export function makeHome(m, api) {
  const h = {
    data: null, key: '', scene: null, building: null, on: false, busy: false, level: 'streets', wanted: 'streets',
    camera: new THREE.PerspectiveCamera(26, 1, 2, 9000), controls: null, pins: [], tag: null,
    trip: null, moved: false, rect: null, readAt: -1e9, held: -1e9, awake: performance.now() + CALM, dist: { streets: 400, city: 900 }, look: null, news: [],
  };
  const ray = new THREE.Raycaster();
  const ground = new THREE.Plane(new THREE.Vector3(0, 1, 0), -1);
  const at = new THREE.Vector3();
  const dom = m.renderer.domElement;
  const shot = document.createElement('canvas');
  shot.className = 'home-shot';
  shot.setAttribute('aria-hidden', 'true');
  shot.style.display = 'none';
  m.container.appendChild(shot);

  const stir = (ms = CALM) => { h.awake = Math.max(h.awake, performance.now() + ms); };
  const report = () => {
    // 'astray': as close as the streets, but looking elsewhere, so the way back is offered.
    const now = h.on ? (h.astray && h.level === 'streets' ? 'astray' : h.level) : m.globe?.out ? 'world' : h.outLevel ?? 'country';
    if (now !== h.told) { h.told = now; api.page('view', now); }
  };

  // ── What the page tells ────────────────────────────────────────────────

  /** data: see dive.js, with home: {ink, gang, reach, held, tag}. Called again after everything the player does. */
  function setData(json) {
    if (h.json === json) return;
    h.json = json;
    h.data = JSON.parse(json);
    const { id, name, owner, home } = h.data;
    tellApart(h.data.corners ?? [], home.ink);
    const key = [id, name, owner, home.lang, home.ink].join('|');
    if (h.scene && key !== h.key) {
      // Another life, another city, other words: the streets are drawn again.
      if (h.on) rebuild(); else drop();
    } else if (h.scene) {
      h.scene.setCorners(h.data.corners);
      h.scene.setPlaces(h.data.places);
      if (home.reach > 0) h.scene.streets.clearMist(0);
      stylePins();
    }
    h.key = key;
    stir();
  }

  function drop() {
    for (const p of h.pins) p.el.remove();
    h.pins = [];
    h.tag?.el.remove();
    h.tag = h.hot = h.walls = null;
    h.scene?.dispose();
    h.scene = null;
  }

  function build() {
    if (h.scene || !h.data) return;
    h.scene = api.build(h.data);
    h.scene.ready.then(() => stir());
    if (h.data.home.reach > 0) h.scene.streets.clearMist(0);
    h.scene.setMode(m.mode);
    makePins();
    h.readAt = -1e9;
  }

  function rebuild() {
    drop();
    build();
    aim(h.level, 0);
  }

  // ── The camera ─────────────────────────────────────────────────────────

  const controls = h.controls = api.controls(h.camera);
  controls.enabled = false;
  controls.enableDamping = true;
  controls.dampingFactor = 0.1;
  controls.screenSpacePanning = false;
  controls.minAzimuthAngle = -0.75;
  controls.maxAzimuthAngle = 0.75;
  controls.minPolarAngle = 0.12;
  controls.maxPolarAngle = 1.15;
  controls.mouseButtons = { LEFT: THREE.MOUSE.PAN, MIDDLE: THREE.MOUSE.DOLLY, RIGHT: THREE.MOUSE.ROTATE };
  controls.touches = { ONE: THREE.TOUCH.PAN, TWO: THREE.TOUCH.DOLLY_ROTATE };
  controls.addEventListener('start', () => { const done = h.trip?.done; h.trip = null; h.grab = true; h.look = null; stir(); done?.(); });
  controls.addEventListener('change', () => {
    if (!h.on || h.trip) return;
    stir();
    h.held = performance.now();
    // A tap takes hold of the map too: only a real move counts.
    if (h.grab) h.moved = true;
    const t = controls.target;
    const [x, z] = [THREE.MathUtils.clamp(t.x, -200, 230), THREE.MathUtils.clamp(t.z, -200, 230)];
    if (x === t.x && z === t.z) return;
    h.camera.position.x += x - t.x;
    h.camera.position.z += z - t.z;
    t.x = x; t.z = z;
  });

  /** The part of the screen that no bar covers, in pixels of the map. */
  function readRect() {
    const box = m.container.getBoundingClientRect();
    const [w, high] = [box.width || 1, box.height || 1];
    const r = { x0: 0, y0: 0, x1: w, y1: high };
    const of = (s) => {
      const el = document.querySelector(s);
      const b = el?.getClientRects().length ? el.getBoundingClientRect() : null;
      return b && b.width > 20 ? b : null;
    };
    const bar = of('.topbar');
    if (bar) r.y0 = bar.bottom - box.top;
    const file = !document.querySelector('.dossier.open') && of('.file');
    if (file && file.width > w * 0.6) r.y0 = Math.max(r.y0, file.bottom - box.top);
    else if (file) r.x0 = Math.min(file.right - box.left, w * 0.45);
    const deck = of('.deck');
    if (deck) r.y1 = Math.min(high, deck.top - box.top);
    if (r.y1 - r.y0 < 140) Object.assign(r, { y0: Math.min(r.y0, high * 0.3), y1: Math.max(r.y1, high * 0.75) });
    return r;
  }

  const same = (a, b) => a && b && ['x0', 'y0', 'x1', 'y1'].every((k) => Math.abs(a[k] - b[k]) < 6);

  /** Centres the picture in the free part of the screen. */
  function offset() {
    const [w, high] = [m.size.x, m.size.y];
    h.camera.aspect = w / high;
    const r = h.rect;
    const dx = Math.round(w / 2 - (r.x0 + r.x1) / 2);
    const dy = Math.round(high / 2 - (r.y0 + r.y1) / 2);
    h.camera.setViewOffset(w, high, dx, dy, w, high);
    h.camera.updateProjectionMatrix();
  }

  const probe = new THREE.PerspectiveCamera();
  /** Where to stand to have the box [x0, x1, z0, z1, top] fill the free part of the screen. */
  function frame([x0, x1, z0, z1, top], tilt, pad) {
    const r = h.rect;
    const [w, high] = [r.x1 - r.x0 - pad[0] * 2, r.y1 - r.y0 - pad[1] - pad[2]];
    const px = m.size.y / (2 * Math.tan((h.camera.fov * Math.PI) / 360));
    const target = new THREE.Vector3((x0 + x1) / 2, 0, (z0 + z1) / 2);
    const dir = new THREE.Vector3(0, Math.sin(tilt), Math.cos(tilt));
    let d = 500;
    for (let k = 0; k < 14; k++) {
      probe.position.copy(target).addScaledVector(dir, d);
      probe.lookAt(target);
      probe.updateMatrixWorld();
      const m4 = probe.matrixWorldInverse;
      let [l, t, rr, b] = [1e9, 1e9, -1e9, -1e9];
      for (const x of [x0, x1]) for (const z of [z0, z1]) for (const y of [0, top]) {
        at.set(x, y, z).applyMatrix4(m4);
        const s = px / Math.max(1, -at.z);
        l = Math.min(l, at.x * s); rr = Math.max(rr, at.x * s);
        t = Math.min(t, -at.y * s); b = Math.max(b, -at.y * s);
      }
      d = THREE.MathUtils.clamp(d * Math.max((rr - l) / w, (b - t) / high), 90, 4000);
      // Up and down the box is not even: slide along the street until it sits in the middle.
      const slip = (t + b) / 2 + (pad[2] - pad[1]) / 2;
      target.z += (slip * d) / px / Math.sin(tilt);
    }
    return { target, pos: target.clone().addScaledVector(dir, d), d };
  }

  function framings() {
    const s = h.scene;
    const [b, p] = [s.block, s.pitch];
    const c = (id) => s.corners.find((x) => x.id === id).b.c;
    const [west, east] = [c('stoop').x - b / 2, c('shelter').x + b / 2];
    const small = m.size.x < 700;
    // The shops below the corners only come along when there is room for them.
    const short = h.rect.y1 - h.rect.y0 < 300;
    const box = [west - 3, east + 8, c('dock9').z - b / 4, c('stoop').z + b / 2 + (short ? 8 : p * 0.7), 20];
    const pad = short ? [6, 4, 2] : small ? [4, 8, 6] : [24, 8, 6];
    const streets = TILTS.map((t) => frame(box, t, pad)).reduce((a, f) => (f.d < a.d * 0.96 ? f : a));
    // Under the mist there is less city to show, so the camera stays closer.
    const wide = s.radius * (h.data.home.reach > 0 ? 0.86 : 0.7);
    h.frames = {
      streets,
      city: frame([-wide, wide, -wide, wide, 40], CITY_TILT, small ? [-30, 30, 6] : [30, 30, 10]),
    };
    h.dist = { streets: h.frames.streets.d, city: h.frames.city.d };
    controls.minDistance = h.dist.streets * 0.45;
    controls.maxDistance = h.dist.city * 1.12;
  }

  function aim(level, ms = 700) {
    if (!h.scene) return Promise.resolve();
    h.wanted = level;
    h.moved = false;
    h.look = null;
    return go(h.frames[level], ms);
  }

  /** Goes there, or is there at once. Resolves on arrival. */
  function go(to, ms) {
    stir();
    h.grab = false;
    if (!ms || api.still()) {
      h.trip = null;
      h.camera.position.copy(to.pos);
      controls.target.copy(to.target);
      return Promise.resolve();
    }
    return new Promise((done) => {
      h.trip?.done?.();
      h.trip = { from: { pos: h.camera.position.clone(), target: controls.target.clone() }, to, start: performance.now(), ms, ease: to.ease ?? smooth, done };
    });
  }

  const wide = () => h.camera.position.distanceTo(controls.target);

  // ── In and out ─────────────────────────────────────────────────────────

  /** Takes a picture of what is on screen: it shrinks or grows away while the other view arrives. */
  function snap(grow) {
    if (api.still()) return;
    const src = dom;
    shot.width = src.width; shot.height = src.height;
    shot.getContext('2d').drawImage(src, 0, 0);
    const [x, y] = grow ?? [m.size.x / 2, m.size.y / 2];
    shot.style.display = 'block';
    shot.style.transformOrigin = `${x}px ${y}px`;
    const to = grow ? 2.6 : 0.24;
    shot.animate(
      [{ transform: 'scale(1)', opacity: 1 }, { opacity: 0.85, offset: 0.35 }, { transform: `scale(${to})`, opacity: 0 }],
      { duration: 620, easing: 'cubic-bezier(.3,.1,.3,1)' },
    ).finished.catch(() => {}).finally(() => { shot.style.display = 'none'; });
  }

  function put(on) {
    h.on = on;
    m.dive = on ? h.face : null;
    controls.enabled = on;
    m.controls.enabled = !on;
    m.container.classList.toggle('diving', on);
    m.container.classList.toggle('home-on', on);
    for (const p of h.pins) p.el.style.display = 'none';
    if (h.tag) h.tag.el.style.display = 'none';
    for (const p of h.pins) p.seen = false;
    stir();
    api.page('home', on ? h.data.id : '');
    report();
  }

  /** Straight there, behind the curtain or behind a scene: nothing to see on the way. */
  function begin(level = 'streets') {
    build();
    h.rect = readRect();
    offset();
    framings();
    h.level = level;
    aim(level, 0);
    put(true);
  }

  async function enter(level = 'streets') {
    if (!h.data || h.busy) return;
    if (h.on) {
      await aim(level);
      return;
    }
    h.busy = true;
    try {
      const c = api.cityAt(h.data.id);
      if (!api.still() && m.open) {
        build();
        await api.travel(api.near(h.data.id, 0), 520);
        api.redraw();
        at.copy(c).project(m.camera);
        snap([(at.x * 0.5 + 0.5) * m.size.x, (-at.y * 0.5 + 0.5) * m.size.y]);
      }
      begin(level);
      if (!api.still() && m.open) {
        // From high above down to the street.
        const f = h.frames[level];
        const far = Math.max(h.dist.city * 1.2, f.d * 1.5);
        const up = new THREE.Vector3(0, 1, 0.42).normalize();
        h.camera.position.copy(f.target).addScaledVector(up, far);
        go({ ...f, ease: easeOut }, 950);
      }
    } finally { h.busy = false; }
  }

  /** Up and away: over the region, or the whole country. */
  async function leave(to = 'region') {
    if (!h.on || h.busy) return;
    h.busy = true;
    controls.enabled = false;
    try {
      if (!api.still()) {
        const t = controls.target;
        const up = new THREE.Vector3(0, 1, 0.3).normalize();
        await go({ target: t.clone(), pos: t.clone().addScaledVector(up, Math.max(wide() * 1.3, h.dist.city * 1.25)), ease: (x) => x * x }, 420);
        api.redraw();
        snap();
      }
      h.outLevel = to;
      put(false);
      api.back();
      const c = api.near(h.data.id, 0);
      m.flight = null;
      m.camera.position.copy(c.pos);
      m.controls.target.copy(c.target);
      if (to === 'country') api.country(); else api.region(h.data.id);
    } finally { h.busy = false; }
  }

  /** The + and − buttons: one step closer to the streets, or one step away. */
  function zoom(by) {
    if (h.busy) return;
    const now = h.on ? h.level : m.globe?.out ? 'world' : h.outLevel ?? 'country';
    if (now === 'world') { if (by > 0) { h.outLevel = 'country'; api.country(); report(); } return; }
    const to = LEVELS[LEVELS.indexOf(now) - by];
    if (!to) {
      // Closer still: the corners from right above the roofs.
      if (by > 0 && h.on) go({ target: controls.target.clone(), pos: controls.target.clone().lerp(h.camera.position, Math.max(0.6, (controls.minDistance * 1.05) / wide())) }, 400);
      else if (by < 0) api.world();
      return;
    }
    if (h.on && LEVELS.indexOf(to) < 2) { aim(to); return; }
    if (h.on) { leave(to); return; }
    if (LEVELS.indexOf(to) < 2) { enter(to); return; }
    h.outLevel = to;
    if (to === 'country') api.country(); else api.region(h.data?.id);
    report();
  }

  // Pinching or wheeling past the end of one view goes on into the next.
  const fingers = new Map();
  let spread = 0;
  const gap = () => { const [a, b] = [...fingers.values()]; return Math.hypot(a[0] - b[0], a[1] - b[1]); };
  const onHome = () => {
    if (!h.data || m.dive || m.flight || h.busy || !m.open) return false;
    const c = api.cityAt(h.data.id);
    return m.camera.position.distanceTo(m.controls.target) < m.controls.minDistance * 1.7 && c.distanceTo(m.controls.target) < 70;
  };
  function push(out) {
    if (h.busy) return;
    if (out && h.on && !h.trip && wide() > controls.maxDistance * 0.985) leave('region');
    else if (!out && onHome()) enter('city');
  }
  dom.addEventListener('wheel', (e) => { h.outLevel = h.on ? h.outLevel : wideLevel(); push(e.deltaY > 0); }, { passive: true });
  dom.addEventListener('pointerdown', (e) => {
    fingers.set(e.pointerId, [e.clientX, e.clientY]);
    if (fingers.size === 2) spread = gap();
    h.down = fingers.size === 1 ? [e.clientX, e.clientY] : null;
  });
  addEventListener('pointermove', (e) => {
    if (!fingers.has(e.pointerId)) return;
    fingers.set(e.pointerId, [e.clientX, e.clientY]);
    if (fingers.size !== 2) return;
    const g = gap();
    if (g < spread * 0.8) push(true); else if (g > spread * 1.25) push(false);
    if (!h.on) { h.outLevel = wideLevel(); report(); }
  });
  for (const ev of ['pointerup', 'pointercancel']) addEventListener(ev, (e) => fingers.delete(e.pointerId));
  /** How far out the country map stands, in the words of the buttons. */
  function wideLevel() {
    return m.camera.position.distanceTo(m.controls.target) > api.countryDist() * 0.72 ? 'country' : 'region';
  }

  /**
   * The marks let every gesture through to the map, or a finger that lands on one could not move it.
   * So the map answers for them: what stands at these pixels of the screen. A whole block answers for
   * its corner, building included.
   */
  function under(e) {
    const box = dom.getBoundingClientRect();
    const [x, y] = [e.clientX - box.left, e.clientY - box.top];
    const hit = (p, by) => p.seen && Math.abs(x - p.x) < p.w / 2 + by && Math.abs(y - p.y) < p.h / 2 + by;
    const city = h.level === 'city';
    if (hit(h.tag, 4)) return h.tag;
    const pin = h.pins.find((p) => hit(p, city ? 4 : 7));
    if (pin) return pin;
    ray.setFromCamera(new THREE.Vector2((x / box.width) * 2 - 1, -(y / box.height) * 2 + 1), h.camera);
    // The eye looks low over the roofs: the ground behind a wall belongs to somebody else.
    h.walls ??= h.scene.scene.children.filter((o) => o.isMesh && !o.isInstancedMesh && o.castShadow);
    const spot = ray.intersectObjects(h.walls, false)[0]?.point ?? ray.ray.intersectPlane(ground, at);
    if (!spot) return null;
    return h.pins.find(({ of: c, corner }) => Math.max(Math.abs(c.b.c.x - spot.x), Math.abs(c.b.c.z - spot.z)) < (h.scene.pitch - 4) / 2 && (corner || shows(c))) ?? null;
  }
  const click = (p) => {
    if (p === h.tag || (p.corner && h.level === 'city')) aim('streets');
    else api.page(p.corner ? 'corner' : 'place', p.of.id);
  };
  /** Its name comes out and its block lights up, under the mouse or under the finger. */
  function heat(p) {
    if (p === h.hot) return;
    h.hot?.el.classList.remove('hot');
    p?.el.classList.add('hot');
    h.hot = p;
    h.scene?.streets.point(p?.corner && h.level === 'streets' ? p.of.id : null);
    dom.style.cursor = p ? 'pointer' : '';
    stir(300);
  }
  let asked = null;
  dom.addEventListener('pointermove', (e) => {
    if (e.pointerType !== 'mouse' || e.buttons) return;
    if (!asked) requestAnimationFrame(() => { const last = asked; asked = null; heat(h.on && !h.busy && !h.trip ? under(last) : null); });
    asked = e;
  });
  dom.addEventListener('pointerleave', () => heat(null));
  // With a keyboard the names come one after the other.
  m.container.addEventListener('focusin', (e) => { const p = h.pins.find((x) => x.el === e.target); if (p && e.target.matches(':focus-visible')) heat(p); });
  m.container.addEventListener('focusout', () => heat(null));
  dom.addEventListener('pointerdown', (e) => { if (e.pointerType !== 'mouse' && h.on && !h.busy && fingers.size === 1) heat(under(e)); });
  for (const ev of ['pointerup', 'pointercancel']) addEventListener(ev, (e) => { if (e.pointerType !== 'mouse') heat(null); });

  // A block is a bigger target than its mark: tapping the building is tapping the corner.
  dom.addEventListener('pointerup', (e) => {
    if (!h.on || h.busy || !h.down || Math.hypot(e.clientX - h.down[0], e.clientY - h.down[1]) > 7) return;
    const pin = under(e);
    if (pin) click(pin);
  });

  // ── Marks and names ────────────────────────────────────────────────────

  const shows = (p) => p.id === 'store' || p.id === 'precinct' || h.level === 'city';
  const drawing = (d) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;

  function makePins() {
    // A name stands on the kerb in front, a mark at the corner of the street: neither hides a shop window.
    const front = (b) => b.c.clone().setY(1.6).add(new THREE.Vector3(0, 0, b.named ? h.scene.block / 2 + 4 : 14));
    const beside = (c) => c.pole.clone().add(new THREE.Vector3(4, 3, 0));
    const add = (el, of, more) => {
      el.type = 'button';
      el.innerHTML = '<i></i><b></b><small></small>';
      const [mark, text, pay] = el.children;
      const pin = { el, of, mark, text, pay, pos: front(of.b), side: more?.corner ? beside(of) : null, name: api.slot(), sizes: [], ...more };
      el.addEventListener('click', () => click(pin));
      h.pins.push(pin);
    };
    for (const c of h.scene.corners) add(document.createElement('button'), c, { corner: true });
    for (const p of h.scene.places) {
      const el = document.createElement('button');
      el.className = `home-pin home-place at-${p.id}`;
      add(el, p);
      h.pins.at(-1).mark.innerHTML = drawing(p.icon);
    }
    const tag = document.createElement('button');
    tag.type = 'button';
    tag.className = 'home-tag';
    tag.addEventListener('click', () => aim('streets'));
    const top = h.scene.corners.find((c) => c.id === 'barber').b.c;
    h.tag = { el: tag, pos: top.clone().setY(16).add(new THREE.Vector3(0, 0, -h.scene.block * 0.7)), ...api.slot() };
    for (const p of [...h.pins, h.tag]) { p.el.style.display = 'none'; m.container.appendChild(p.el); }
    stylePins();
  }

  function stylePins() {
    if (!h.scene) return;
    for (const p of h.pins) {
      const c = p.of;
      p.sizes = [];
      p.text.textContent = c.label;
      if (!p.corner) {
        p.el.classList.toggle('is-held', !!c.holder);
        p.el.style.setProperty('--gang', `#${neon(c.holder === 'you' ? h.data.home.ink : h.data.old_ink ?? h.data.ink).getHexString()}`);
        p.el.setAttribute('aria-label', c.label);
        continue;
      }
      for (const [name, on] of Object.entries({ 'home-pin': true, 'is-you': c.holder === 'you', 'is-gang': c.holder !== 'you' && c.holder !== 'open', 'is-open': c.holder === 'open', contested: c.contested, next: c.next })) p.el.classList.toggle(name, !!on);
      p.el.style.setProperty('--gang', `#${neon(c.ink).getHexString()}`);
      const face = c.contested ? 'fight' : c.holder;
      if (MARKS[face]) p.mark.innerHTML = drawing(MARKS[face]); else p.mark.textContent = initial(c.who);
      p.pay.textContent = c.pay ?? '';
      p.el.setAttribute('aria-label', [c.label, c.who || c.free, c.next ? h.data.home.next : ''].filter(Boolean).join('. '));
    }
    h.tag.el.textContent = h.data.home.tag;
    h.tag.w = 0;
  }
  // The names are measured again once their letters are there.
  document.fonts?.load('700 16px "Barlow Condensed"').then(() => { for (const p of h.pins) p.sizes = []; stir(EASE); }).catch(() => {});

  /** A name is only there when it helps: the next corner to take, one that somebody wants, one being looked at. */
  const speaks = (p) => p === h.hot || (p.corner && (p.of.next || p.of.contested || p.of.id === h.look));
  const rank = (p) => (p === h.hot ? -2 : p.of.id === h.look ? -1 : p.of.next ? 0 : p.of.contested ? 1 : p.corner ? 2 : 3);
  const spots = Array.from({ length: 3 }, () => [0, 0]);

  function show(p, on) {
    if (p.seen === on) return;
    p.seen = on;
    p.el.style.display = on ? 'flex' : 'none';
    p.x = NaN;
  }

  /** Shows its name or not; how much room it takes then is only measured once. */
  function say(p, on) {
    if (p.said !== on) { p.said = on; p.el.classList.toggle('says', on); }
    [p.w, p.h] = p.sizes[+on] ??= [p.el.offsetWidth, p.el.offsetHeight];
  }

  function moveTo(p, x, y) {
    x = Math.round(x); y = Math.round(y);
    if (p.x === x && p.y === y) return;
    p.x = x; p.y = y;
    p.el.style.transform = `translate(${x}px, ${y}px) translate(-50%, -50%)`;
  }

  function layout() {
    const [w, high] = [m.size.x, m.size.y];
    const P = m.placer;
    h.camera.updateMatrixWorld();
    P.start();
    const r = h.rect;
    P.block(-1e5, -1e5, 1e5, r.y0 - 2);
    P.block(-1e5, r.y1 + 2, 1e5, 1e5);
    P.block(-1e5, -1e5, r.x0 - 1, 1e5);
    P.block(r.x1 + 1, -1e5, 1e5, 1e5);
    const city = h.level === 'city';
    if (city !== h.wasCity) {
      h.wasCity = city;
      m.container.classList.toggle('home-far', city);
      for (const p of h.pins) p.sizes = [];
    }
    show(h.tag, city);
    if (city) {
      const s = api.toScreen(h.tag.pos, 0, h.camera, w, high);
      if (!h.tag.w) { h.tag.w = h.tag.el.offsetWidth; h.tag.h = h.tag.el.offsetHeight; }
      // Above the streets, as low as it can stand without hiding a place.
      const [tx, half, tall] = [s.x, h.tag.w / 2 + 14, h.tag.h / 2];
      let ty = s.y - tall;
      const over = h.pins.filter((p) => !p.corner).map((p) => api.toScreen(p.pos, 0, h.camera, w, high)).map((q) => [q.x, q.y])
        .filter(([x]) => Math.abs(x - tx) < half).sort((a, b) => b[1] - a[1]);
      for (const [, y] of over) if (Math.abs(y - ty) < tall + 14 && y - 16 - h.tag.h > r.y0) ty = y - 16 - tall;
      P.block(tx - h.tag.w / 2, ty - tall, tx + h.tag.w / 2, ty + tall);
      moveTo(h.tag, tx, ty);
    }
    let seen = 0;
    for (const p of [...h.pins].sort((a, b) => rank(a) - rank(b))) {
      const s = api.toScreen(p.pos, 0, h.camera, w, high);
      const [x, y] = [s.x, s.y];
      const near = s.z > 0 && x > r.x0 + 12 && x < r.x1 - 12 && y > r.y0 + 6 && y < r.y1 + 40;
      if (near && p.corner && y < r.y1 + 10) seen++;
      if (!near || (!p.corner && !shows(p.of))) { show(p, false); continue; }
      show(p, true);
      // A corner of the streets seen from afar is only a light.
      const wants = speaks(p) && !(city && p.corner);
      say(p, wants);
      if (wants) {
        const it = p.name;
        [it.w, it.h] = [p.w, p.h];
        const [left, right] = [r.x0 + p.w / 2 + 10, r.x1 - p.w / 2 - 10];
        const side = Math.max(left, Math.min(x, right));
        [0, 12, -12].forEach((by, k) => { spots[k][0] = side; spots[k][1] = Math.min(y, r.y1 - p.h / 2 - 3) + by; });
        it.at = P.place(it, spots, 3);
        if (it.at >= 0) { moveTo(p, spots[it.at][0], spots[it.at][1]); continue; }
        say(p, false);
      }
      const [half, tall] = [p.w / 2, p.h / 2];
      let [px, py] = [x, Math.min(y, r.y1 - tall - 3)];
      if (p.side && !city && m.mode !== 'money') { const q = api.toScreen(p.side, 0, h.camera, w, high); [px, py] = [q.x, q.y]; }
      // Under a name there is no room for a mark: the block itself still answers the finger.
      if (!P.free(px - half, py - tall, px + half, py + tall)) { show(p, false); continue; }
      P.block(px - half, py - tall, px + half, py + tall);
      moveTo(p, px, py);
    }
    if (h.trip || h.look) return;
    const astray = seen < 5;
    if (astray !== h.astray) { h.astray = astray; report(); }
  }

  // ── Every frame ────────────────────────────────────────────────────────

  let clock = 0;
  function draw(now, dt) {
    if (now - h.readAt > 900 || h.forW !== m.size.x || h.forH !== m.size.y) {
      h.readAt = now;
      const r = readRect();
      if (!same(r, h.rect) || h.forW !== m.size.x || h.forH !== m.size.y) {
        Object.assign(h, { rect: r, forW: m.size.x, forH: m.size.y });
        offset();
        framings();
        // The bars moved: the streets settle in what is left, unless the player is looking elsewhere.
        if (!h.moved && !h.trip && !h.look) aim(h.wanted, m.open ? 450 : 0);
      }
    }
    if (h.trip) {
      const t = Math.min(1, (now - h.trip.start) / h.trip.ms);
      const k = h.trip.ease(t);
      h.camera.position.lerpVectors(h.trip.from.pos, h.trip.to.pos, k);
      controls.target.lerpVectors(h.trip.from.target, h.trip.to.target, k);
      h.camera.lookAt(controls.target);
      if (t >= 1) { const { done } = h.trip; h.trip = null; done?.(); }
      stir(CALM);
    } else controls.update(dt);
    const level = wide() > (h.dist.streets + h.dist.city) / 2 ? 'city' : 'streets';
    if (level !== h.level) { h.level = level; report(); }
    // Left alone, the street quiets down, then stands still: nothing more to draw.
    const calm = THREE.MathUtils.clamp((h.awake - now) / EASE, 0, 1);
    clock += dt * 1000 * calm;
    if (h.scene.streets.update(now, api.still())) stir(EASE);
    h.scene.update(clock, dt * calm);
    layout();
    if (h.scene.fresh) { h.scene.fresh = false; m.renderer.shadowMap.needsUpdate = true; }
    m.renderer.render(h.scene.scene, h.camera);
    for (const p of m.pulses) { m.scene.remove(p.ring); p.ring.material.dispose(); }
    m.pulses.length = 0;
  }

  /** Milliseconds until the next picture. */
  function rest(now) {
    // At full speed under the finger, and while the map glides on after it.
    if (h.trip || now < m.awake || now - h.held < 300) return 0;
    if (now >= h.awake) return 1e9;
    return m.veil ? 125 : m.small ? 33 : 16;
  }

  // The bars and the size of the page may change while nothing is drawn.
  setInterval(() => { if (h.on && performance.now() > h.awake && !document.hidden && !same(readRect(), h.rect)) stir(EASE); }, 1200);
  dom.addEventListener('pointermove', (e) => { if (h.on && e.pointerType !== 'mouse') stir(); });

  // ── News from the street ───────────────────────────────────────────────

  const free = () => !document.hidden && !document.querySelector(COVER);
  const until = async (ok, ms) => { const end = performance.now() + ms; while (!ok() && performance.now() < end) await new Promise((r) => setTimeout(r, 120)); return ok(); };

  /** A corner changed hands: a look at it, the flags, a burst. how: 'lost' | 'won' */
  async function corner(id, how) {
    if (!h.on || !h.scene) return;
    // The page sends the new colours right after the news.
    await new Promise((r) => setTimeout(r, 60));
    if (!(await until(free, how === 'won' ? 25000 : 4000)) || !h.on) return;
    const c = h.scene.corners.find((x) => x.id === id);
    if (!c) return;
    const f = h.frames.streets;
    const target = f.target.clone().lerp(new THREE.Vector3(c.b.c.x, 0, c.b.c.z + 6), 0.75);
    h.look = id;
    await go({ target, pos: target.clone().add(f.pos.clone().sub(f.target).multiplyScalar(0.72)) }, 520);
    if (!h.on) return;
    const now = performance.now();
    h.scene.streets.flip(id, now);
    stir(CALM);
    const p = h.pins.find((x) => x.corner && x.of.id === id);
    p?.el.classList.add(how === 'lost' ? 'fell' : 'rose');
    setTimeout(() => {
      p?.el.classList.remove('fell', 'rose');
      if (!h.on) return;
      const s = api.toScreen(c.pos.clone().add(new THREE.Vector3(0, 10, -16)), 0, h.camera, m.size.x, m.size.y);
      const box = m.container.getBoundingClientRect();
      if (how === 'won') import('/js/juice.js').then((j) => j.burst({ size: 'small', from: { x: box.left + s.x, y: box.top + s.y } })).catch(() => {});
    }, 700);
    setTimeout(() => { if (h.on && h.look === id && !h.moved) aim('streets', 700); else if (h.look === id) h.look = null; }, how === 'lost' ? 3600 : 2300);
  }

  /** The name has travelled: the mist lifts, or the camera rises over the region or the country. */
  async function open(level) {
    if (!h.data) return;
    if (level === 1) {
      if (!h.on) return;
      h.scene.streets.clearMist(performance.now());
      await aim('city', 1500);
      stir();
      return;
    }
    if (h.on) await leave(level === 2 ? 'region' : 'country');
    else if (level === 2) api.region(h.data.id);
    else api.country();
  }

  h.face = { home: true, shown: true, camera: h.camera, controls, pins: [], city: null };
  return {
    h, setData, build, begin, enter, leave, zoom, draw, rest, corner, open, report, wideLevel, stir,
    setMode(mode) {
      // The page repeats itself every few seconds; the same words again must not wake a map at rest.
      if (h.mode === mode) return;
      h.mode = mode;
      h.scene?.setMode(mode);
      for (const p of h.pins) p.sizes = [];
      stir();
    },
    get on() { return h.on; },
    get ready() { return !!h.data; },
  };
}
