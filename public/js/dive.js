// A city at night, built from its id: blocks held by gangs, your corners, traffic, the law, the places you can walk into.
import * as THREE from 'three';
import { PEOPLE, SUN, early, pavement, personGeometry, propGeometry, sheet, sizeOf, street } from '/js/brick.js';
import { Kit, PAINTS, building, surroundings, themeOf } from '/js/skyline.js';
import { CORNERS_AT, DAY, PLACES_AT, SUDS_AT, cornerBuilding, dressHome, lowAt } from '/js/blocks.js';

const BLOCK = 40;
const STREET = 14;
const GRID = 8;
const PITCH = BLOCK + STREET;
const HALF = (GRID * PITCH - STREET) / 2;
/** The blocks and the street that runs around them. */
const GROUND = (HALF + STREET) * 2;
const RED = 0xe0261d;
/** The column of blocks a river takes. */
const RIVER = 2;

function rng(seedText) {
  let h = 2166136261;
  for (const ch of seedText) h = Math.imul(h ^ ch.charCodeAt(0), 16777619);
  let s = h >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function canvasTexture(w, h, draw) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  draw(c.getContext('2d'), w, h);
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  return t;
}

function glowTexture() {
  return canvasTexture(64, 64, (g, w) => {
    const r = g.createRadialGradient(w / 2, w / 2, 0, w / 2, w / 2, w / 2);
    r.addColorStop(0, 'rgba(255,255,255,1)');
    r.addColorStop(0.3, 'rgba(255,255,255,0.45)');
    r.addColorStop(1, 'rgba(255,255,255,0)');
    g.fillStyle = r;
    g.fillRect(0, 0, w, w);
  });
}

const blockCenter = (i, j) => new THREE.Vector3(-HALF + i * PITCH + BLOCK / 2, 0, -HALF + j * PITCH + BLOCK / 2);

/**
 * The houses that fill the blocks: [front, how often in a low street, how often in a high one].
 * Every city has the same ones, washed in its own colours.
 */
const HOUSES = [
  ['f_low', 5, 1], ['f_ware', 3, 1], ['brown1', 2, 1], ['brown3', 2, 1], ['store', 3, 0], ['f_tan', 0, 4], ['f_tene', 0, 5], ['f_mans', 0, 4],
  ['f_loft', 0, 3], ['f_pale', 0, 4], ['f_stone', 0, 3], ['f_tower', 0, 0],
];
early();

/** A point drawn as large as a sprite of the same size, for a camera of `FOV` degrees. */
const FOV = 40;
const SPRITE = 1 / Math.tan((FOV * Math.PI) / 360);

/**
 * data: {id, name, owner, ink, rivals: [{owner, ink}], heat, hour, mine, income,
 *        places: [{id, label, kind, icon, holder}] — the gang's four places, the boss's room, and at home the shop and the law,
 *        corners: [{id, district, label, holder, contested, take}], districts: [{id, name}]}
 *        — corners and districts only in the player's own city. home: true for the player's own streets,
 *        seen by day and laid out by blocks.js.
 * emblem(owner) gives a gang badge texture.
 */
export function buildCity(data, emblem) {
  const rand = rng(data.id);
  const scene = new THREE.Scene();
  const home = !!data.home;
  const night = !home && (data.hour >= 19 || data.hour < 6);
  const theme = themeOf(data.id);
  const kit = new Kit(night);
  const sky = home ? DAY.mist : night ? 0x141a2c : data.hour < 9 || data.hour >= 17 ? 0x4a2f45 : 0x5f7590;
  scene.background = new THREE.Color(sky);
  scene.fog = home ? new THREE.Fog(sky, 1300, 3600) : new THREE.Fog(sky, 520, 1250);
  scene.add(new THREE.HemisphereLight(night ? 0x93a5d6 : home ? 0xfff2de : 0xd6def0, home ? 0xa08f78 : 0x4a3b30, night ? 1.5 : 1.5));
  const moon = new THREE.DirectionalLight(night ? 0x9fb2ff : 0xffe2c0, night ? 1.5 : 2.4);
  moon.position.copy(SUN).multiplyScalar(700);
  moon.castShadow = true;
  // The streets stand still: their shadows are drawn once, see `fresh`.
  moon.shadow.mapSize.setScalar(Math.min(innerWidth, innerHeight) < 700 ? 1024 : 2048);
  Object.assign(moon.shadow.camera, { left: -250, right: 250, top: 250, bottom: -250, near: 200, far: 1250 });
  moon.shadow.bias = -0.0015;
  moon.shadow.intensity = night ? 0.6 : 0.72;
  scene.add(moon);

  const disposables = [];
  const keep = (x) => { disposables.push(x); return x; };
  // The picture of its shadows goes with the city.
  keep(moon);
  const glow = keep(glowTexture());
  const makeGlow = (color, size, opacity = 1) => {
    const s = new THREE.Sprite(keep(new THREE.SpriteMaterial({
      map: glow, color, transparent: true, opacity, depthWrite: false, blending: THREE.AdditiveBlending,
    })));
    s.scale.setScalar(size);
    return s;
  };
  /** Many glows of one kind, one draw call: positions is a flat array of x, y, z. */
  const makeGlows = (positions, color, size, opacity = 1) => {
    const geo = keep(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(positions), 3));
    const points = new THREE.Points(geo, keep(new THREE.PointsMaterial({
      map: glow, color, size: size * SPRITE, transparent: true, opacity, depthWrite: false, blending: THREE.AdditiveBlending,
    })));
    points.frustumCulled = false;
    scene.add(points);
    return points;
  };

  // One picture a block wide, laid so that its crossings fall on ours.
  const road = keep(street().t.clone());
  road.repeat.set(GROUND / PITCH, GROUND / PITCH);
  road.offset.set(-STREET / PITCH, (STREET - GROUND) / PITCH);
  const ground = new THREE.Mesh(
    keep(new THREE.PlaneGeometry(GROUND, GROUND)),
    keep(new THREE.MeshLambertMaterial({ map: road, color: night ? 0x5a5c74 : 0xffffff })),
  );
  ground.receiveShadow = true;
  ground.rotation.x = -Math.PI / 2;
  scene.add(ground);
  const flat = (w, d, color, x, y, z) => {
    const mesh = new THREE.Mesh(keep(new THREE.PlaneGeometry(w, d)), keep(new THREE.MeshBasicMaterial({ color })));
    mesh.rotation.x = -Math.PI / 2;
    mesh.position.set(x, y, z);
    scene.add(mesh);
  };
  const water = night ? 0x1d4668 : home ? 0x6d949c : 0x3d7fa8;
  flat(home ? 9000 : 3000, home ? 9000 : 3000, home ? DAY.land : theme.land ?? (theme.snow ? 0x6a7486 : 0x29331f), 0, -2, 0);
  if (theme.water === 'sea') flat(3000, 1400, water, 0, 0.3, -HALF - 24 - 700);
  if (theme.water === 'river') {
    // The river takes a column of blocks; the streets cross it as bridges.
    for (let j = 0; j < GRID; j++) flat(BLOCK + 4, BLOCK + 2, water, blockCenter(RIVER, j).x, 0.5, blockCenter(RIVER, j).z);
    for (const z of [-1, 1]) flat(BLOCK + 4, 1000, water, blockCenter(RIVER, 0).x, 0.4, z * (HALF + 500));
  }

  // The places a player walks into stand low, on blocks of their own, with nothing tall in front.
  const lots = [];
  const jitter = () => Math.floor(rand() * 2);
  const sites = home ? { ...PLACES_AT } : {
    s0: [1 - jitter(), 5 + jitter()], s1: [4 + jitter(), 6], s2: [6, 3 + jitter()], s3: [5 + jitter(), 0], boss: [3 + jitter(), 3],
    store: [3 + jitter(), 5], precinct: [0, 2 + jitter()],
  };
  const built = data.places.filter((p) => sites[p.id]);
  // Ships unload by the water.
  const dock = built.find((p) => p.kind === 'docks');
  if (dock && theme.water && !home) {
    const wet = theme.water === 'sea' ? [5, 0] : [RIVER + 1, 1];
    const other = Object.keys(sites).find((k) => sites[k][0] === wet[0] && sites[k][1] === wet[1]);
    if (other && other !== dock.id) sites[other] = sites[dock.id];
    sites[dock.id] = wet;
  }
  const siteOf = (i, j) => built.find((p) => sites[p.id][0] === i && sites[p.id][1] === j);
  const inFront = (i, j) => home ? lowAt(i, j) : built.some((p) => {
    const [a, b] = [i - sites[p.id][0], j - sites[p.id][1]];
    return a >= 0 && b >= 0 && a <= 1 && b <= 1;
  });

  // Districts: a handful of seeds, most held by the city's owner, the edges by rivals.
  const crews = [{ owner: data.owner, ink: data.ink }, ...data.rivals.slice(0, 2)];
  const seeds = Array.from({ length: 4 }, () => ({ i: 1 + rand() * (GRID - 2), j: 1 + rand() * (GRID - 2), crew: 0 }));
  crews.slice(1).forEach((_, r) => {
    const t = rand() * GRID;
    const corner = [[t, -0.5], [GRID + 0.5, t], [t, GRID + 0.5], [-0.5, t]][Math.floor(rand() * 4)];
    seeds.push({ i: corner[0], j: corner[1], crew: r + 1 });
  });
  const districtOf = (i, j) => {
    let best = 0;
    let bd = Infinity;
    seeds.forEach((s, k) => {
      const d = (s.i - i - 0.5) ** 2 + (s.j - j - 0.5) ** 2;
      if (d < bd) { bd = d; best = k; }
    });
    return best;
  };

  const worth = Math.min(data.income ?? 2000, 4800) / 4800;
  const blocks = [];
  const tallest = new Map();
  // One instanced slab per block, and one mesh of towers per window pattern.
  const slabs = new THREE.InstancedMesh(
    keep(new THREE.BoxGeometry(BLOCK, 1.2, BLOCK)), keep(new THREE.MeshLambertMaterial({ map: pavement().t })), GRID * GRID,
  );
  keep(slabs);
  slabs.frustumCulled = false;
  slabs.receiveShadow = true;
  // The ground of a gang glows a little in its own colour.
  slabs.material.onBeforeCompile = (s) => {
    s.fragmentShader = s.fragmentShader.replace('#include <emissivemap_fragment>',
      `totalEmissiveRadiance += diffuseColor.rgb * ${home ? '0.06' : '0.46'};`);
  };
  scene.add(slabs);
  const wash = new THREE.Color();
  /** A row of houses wall to wall, from `x0` to `x1`. `reach` is how high the block may go. */
  const row = (x0, x1, z, d, reach, k, crew) => {
    let x = x0;
    while (x1 - x > 9.5) {
      const room = x1 - x;
      const fit = HOUSES.filter(([name]) => sizeOf(name)[0] < room * 1.25 && sizeOf(name)[1] < Math.max(reach, 21));
      const odds = fit.map(([name, low, high]) => (reach < 22 ? low : name === 'f_tower' ? (reach > 60 ? 6 : 0) : high));
      let pick = rand() * odds.reduce((a, b) => a + b, 0);
      const name = (fit.find((_, i) => (pick -= odds[i]) < 0) ?? fit[0])[0];
      let w = sizeOf(name)[0] * (0.92 + rand() * 0.16);
      // The last one takes what is left, unless that would pull it out of shape.
      if (room - w < 9) w = Math.min(room, sizeOf(name)[0] * 1.25);
      const by = 0.86 + rand() * 0.2;
      wash.set(theme.walls[Math.floor(rand() * theme.walls.length)]).multiplyScalar(1.5).lerp(new THREE.Color(0xffffff), home ? 0.8 : 0.45).multiplyScalar(by);
      const h = kit.walls.house(name, w, d, x + w / 2, 1.2, z, { side: rand() < 0.5 ? 'side' : name, tint: wash.getHex() });
      if (h > 22 && rand() < 0.3) kit.prop('watertower', x + w / 2 + (rand() - 0.5) * w * 0.3, 1.2 + h, z, rand() * 3, 0.9);
      const top = tallest.get(k);
      if (!top || top.h < h) tallest.set(k, { h, pos: new THREE.Vector3(x + w / 2, 1.2 + h, z), crew });
      x += w;
    }
  };
  for (let i = 0; i < GRID; i++) {
    for (let j = 0; j < GRID; j++) {
      if (theme.water === 'river' && i === RIVER) continue;
      const k = districtOf(i, j);
      const crew = crews[seeds[k].crew] ?? crews[0];
      const c = blockCenter(i, j);
      const ink = new THREE.Color(crew.ink);
      const n = blocks.length;
      slabs.setMatrixAt(n, new THREE.Matrix4().makeTranslation(c.x, 0.6, c.z));
      // By day the pavement only leans towards the colour of the gang that runs the block.
      slabs.setColorAt(n, home ? new THREE.Color(0xe8dfcd).lerp(ink, 0.18) : ink.multiplyScalar(0.6));
      const centre = 1 - Math.min(1, Math.hypot(i - GRID / 2 + 0.5, j - GRID / 2 + 0.5) / (GRID * 0.6));
      const named = home && Object.keys(CORNERS_AT).find((id) => CORNERS_AT[id][0] === i && CORNERS_AT[id][1] === j);
      if (named || (home && SUDS_AT[0] === i && SUDS_AT[1] === j)) {
        if (named) cornerBuilding(kit, named, c.x, c.z);
        else building(kit, 'wash', c.x, c.z);
        blocks.push({ n, i, j, k, c, crew, named });
        continue;
      }
      const site = siteOf(i, j);
      if (site) {
        building(kit, site.kind, c.x, c.z);
        blocks.push({ n, i, j, k, c, crew, site });
        continue;
      }
      if (rand() < 0.55) lots.push([c.x + BLOCK / 2 - 1, c.z + (rand() - 0.5) * 30], [c.x + (rand() - 0.5) * 30, c.z + BLOCK / 2 - 1]);
      // Two rows back to back, with a yard between them.
      const low = inFront(i, j);
      for (const side of [-1, 1]) {
        const reach = low ? 20 : 20 + centre * centre * (40 + worth * 70) * (0.5 + rand()) * (theme.tall ?? 1);
        row(c.x - BLOCK / 2 + 1, c.x + BLOCK / 2 - 1, c.z + side * 10, 15, reach, k, crew);
      }
      blocks.push({ n, i, j, k, c, crew });
    }
  }
  slabs.count = blocks.length;

  // A neon gang sign on the tallest roof of every district.
  const signs = [];
  for (const { h, pos, crew } of home ? [] : tallest.values()) {
    const sprite = new THREE.Sprite(keep(new THREE.SpriteMaterial({ map: emblem(crew.owner), alphaTest: 0.03, transparent: true, depthWrite: false, toneMapped: false })));
    sprite.scale.setScalar(22);
    sprite.position.copy(pos).setY(pos.y + 16);
    const halo = makeGlow(new THREE.Color(crew.ink), 60, 0.6);
    halo.position.copy(sprite.position);
    const mast = new THREE.Mesh(keep(new THREE.CylinderGeometry(0.5, 0.5, 6, 6)), keep(new THREE.MeshBasicMaterial({ color: 0x222222 })));
    mast.position.copy(pos).setY(pos.y + 3);
    scene.add(halo, sprite, mast);
    signs.push({ sprite, halo, h, phase: rand() * 6 });
  }

  const inkOf = (holder) => ({
    you: new THREE.Color(data.home?.ink ?? RED),
    owner: new THREE.Color(data.old_ink ?? crews[0].ink),
    open: new THREE.Color(0xf6f1e3),
  })[holder] ?? new THREE.Color(0xf6f1e3);
  // The named corners of the player's own neighbourhood, each on its own block.
  const corners = [];
  const named = data.corners ?? [];
  const padFor = (b, color, opacity) => {
    const pad = new THREE.Mesh(keep(new THREE.BoxGeometry(BLOCK + 4, 1.6, BLOCK + 4)), new THREE.MeshBasicMaterial({
      color, transparent: true, opacity, depthWrite: false,
    }));
    pad.position.set(b.c.x, 0.5, b.c.z);
    const beam = new THREE.Sprite(new THREE.SpriteMaterial({
      map: glow, color, transparent: true, opacity: 0.9, depthWrite: false, blending: THREE.AdditiveBlending,
    }));
    beam.scale.setScalar(46);
    beam.position.set(b.c.x, 6, b.c.z);
    scene.add(pad, beam);
    return { pad, beam };
  };
  let streets = null;
  if (home) {
    for (const c of named) {
      const b = blocks.find((x) => x.named === c.id);
      if (b) corners.push({ ...c, b, pos: new THREE.Vector3(b.c.x, 2, b.c.z + BLOCK / 2 + 7) });
    }
    streets = dressHome({ scene, keep, corners, districts: data.districts, block: BLOCK, street: STREET });
  }
  // Only the player's own streets have map modes.
  const setMode = (mode) => streets?.setMode(mode);

  // Street lamps at the crossings.
  const lamps = [];
  for (let i = 0; i <= GRID; i++) {
    for (let j = 0; j <= GRID; j++) {
      if (rand() < 0.35) continue;
      const [x, z] = [-HALF - STREET + i * PITCH, -HALF + j * PITCH];
      kit.prop('streetlight', x - 2, 1, z + 2, 0);
      lamps.push(x + 1.6, 10.6, z + 2);
      if (rand() < 0.4) kit.prop('trafficlight', x - 1.6, 1, z - STREET - 1.6, Math.PI);
      if (rand() < 0.4) kit.prop('firehydrant', x - 1.8, 1, z + 12, 0);
    }
  }

  if (!home) makeGlows(lamps, night ? 0xffb760 : 0xffe9c8, night ? 26 : 12, night ? 0.55 : 0.25);

  // Traffic, and the law in proportion to the heat.
  const cars = [];
  const cops = Math.min(8, 1 + Math.floor((data.heat ?? 0) / 12));
  const lanes = GRID + 1;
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
      offset: -HALF - STREET / 2 + lane * PITCH + (dir > 0 ? 3 : -3),
      t: rand() * (HALF * 2 + 80) - HALF - 40,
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
    return { n, c: b.c, t: rand() * 4, y: b.named ? 1.7 : 1.2, r: BLOCK / 2 - 2.6 + rand() * 1.4, pace: (rand() < 0.5 ? -1 : 1) * (rand() < 0.3 ? 0 : 0.05 + rand() * 0.04), turn: rand() * 6, m: new THREE.Matrix4() };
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

  // The places, put where they belong.
  const TOPS = { docks: 42, boss: 42, pawn: 32, precinct: 36 };
  const places = blocks.filter((b) => b.site).map((b) => {
    const p = { ...b.site, b, pos: b.c.clone().setY(TOPS[b.site.kind] ?? 24) };
    if (p.holder) Object.assign(p, padFor(b, inkOf(p.holder), 0.75));
    if (home && p.beam) p.beam.visible = false;
    return p;
  });
  const placeInk = (p) => (p.holder === 'you' ? new THREE.Color(data.home?.ink ?? RED) : new THREE.Color(data.old_ink ?? crews[0].ink).lerp(new THREE.Color(0xffffff), 0.25));
  function setPlaces(list) {
    for (const p of places) {
      const now = list.find((x) => x.id === p.id);
      if (!now) continue;
      Object.assign(p, { holder: now.holder, label: now.label });
      if (!p.pad) continue;
      p.pad.material.color.copy(placeInk(p));
      p.beam.material.color.copy(placeInk(p));
    }
  }
  setPlaces(data.places);
  const law = places.find((p) => p.id === 'precinct');
  const precinctLamp = makeGlow(0x2a6bff, home ? 20 : 40, home ? 0.5 : 0.9);
  precinctLamp.visible = !!law;
  if (law) precinctLamp.position.copy(law.b.c).setY(18);
  scene.add(precinctLamp);

  surroundings(kit, theme, { half: HALF, name: data.name, rand, lots });
  scene.add(...kit.meshes(keep));
  // The shadows are drawn again when the walls arrive.
  const face = { fresh: true, ready: Promise.all([sheet(night), street(), pavement()].map((p) => p.ready)).then(() => { road.needsUpdate = true; face.fresh = true; }) };

  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  // The lamps of a car mean nothing by day; the law keeps its own.
  if (home) for (const l of lights.slice(0, 2)) l[0].visible = false;
  let placed = false;
  function update(time, delta) {
    const now = still ? 0 : time;
    const dt = still ? 0 : delta;
    if (still && placed) return;
    placed = true;
    for (let n = 0; n < cars.length; n++) {
      const c = cars[n];
      c.t += c.dir * c.speed * dt;
      const span = HALF + 40;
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
    for (const s of signs) {
      const buzz = Math.sin(now / 90 + s.phase) > 0.96 ? 0.35 : 1;
      s.halo.material.opacity = 0.55 * buzz;
    }
    const beat = 0.6 + Math.sin(now / 260) * 0.3;
    for (const p of places) {
      if (!p.pad) continue;
      p.pad.material.opacity = p.holder === 'you' ? 0.6 + beat * 0.4 : 0.7;
      p.beam.material.opacity = p.holder === 'you' ? 0.9 : 0.5;
    }
    precinctLamp.material.opacity = 0.5 + Math.abs(Math.sin(now / 400)) * 0.5;
  }

  function dispose() {
    for (const d of disposables) d.dispose();
    for (const c of places.filter((p) => p.beam)) {
      c.pad.material.dispose();
      c.beam.material.dispose();
    }
  }

  return Object.assign(face, {
    scene, places, corners, streets, setPlaces, update, dispose, radius: HALF, block: BLOCK, pitch: PITCH,
    setCorners: streets?.setCorners,
    setMode,
  });
}
