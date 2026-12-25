// A city at night, built from its id: blocks held by gangs, your corners, traffic, the law, the places you can walk into.
import * as THREE from 'three';
import { SUN, early, pavement, sheet, street } from '/js/brick.js';
import { makeLife } from '/js/life.js';
import { building } from '/js/places.js';
import { Kit, hills, landmark, themeOf } from '/js/skyline.js';
import { Town, elevated } from '/js/town.js';
import { farLights, farSide, highway, hourOf, landPicture, lastBlock, lastStreets, seaShape, shoreBand, boats, skyDome, skyOf, waterPicture } from '/js/outside.js';
import { CORNERS_AT, DAY, PLACES_AT, SUDS_AT, dressHome, lowAt } from '/js/blocks.js';
import { cornerBuilding } from '/js/corners.js';

const BLOCK = 40;
const STREET = 14;
const GRID = 8;
const PITCH = BLOCK + STREET;
const HALF = (GRID * PITCH - STREET) / 2;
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

/** The player's own streets are laid out by hand; every other block is houses. By [column, row]. */
const HOME_KINDS = {
  '2,3': 'church', '2,4': 'court', '2,5': 'ring', '2,6': 'lot', '6,3': 'dirt', '6,4': 'ring', '6,5': 'park', '6,6': 'rows', '1,4': 'flats', '7,3': 'works', '7,4': 'flats',
  '1,3': 'ring', '3,2': 'rows', '4,2': 'ring', '5,2': 'rows', '2,2': 'flats', '6,2': 'works', '1,6': 'dirt', '3,7': 'rows', '4,7': 'park', '5,7': 'rows', '2,7': 'rows', '6,7': 'lot',
};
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
  // The player's own streets are always seen in the evening, when the signs come on.
  const night = home || data.hour >= 19 || data.hour < 6;
  const theme = themeOf(data.id);
  const kit = new Kit(night);
  kit.south = home;
  const when = home ? 'night' : hourOf(data.hour);
  const colors = skyOf(when, theme);
  const sky = home ? DAY.mist : colors[0];
  scene.background = new THREE.Color(sky);
  scene.fog = home ? new THREE.Fog(sky, 1300, 3600) : new THREE.Fog(sky, 430, 1500);
  scene.add(new THREE.HemisphereLight(night ? 0x93a5d6 : when === 'dusk' ? 0xf0c0c8 : 0xd6def0, night ? 0x3a2f48 : 0x6a5040, night ? 1.7 : 1.5));
  const moon = new THREE.DirectionalLight(night ? 0xff9a78 : when === 'dusk' ? 0xffa070 : 0xffd9a8, night ? 1.3 : 2.6);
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
      map: glow, color, transparent: true, opacity, depthWrite: false, blending: THREE.AdditiveBlending, fog: false,
    })));
    s.scale.setScalar(size);
    return s;
  };
  /** Many glows of one kind, one draw call: positions is a flat array of x, y, z. */
  const makeGlows = (positions, color, size, opacity = 1) => {
    const geo = keep(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(positions), 3));
    const points = new THREE.Points(geo, keep(new THREE.PointsMaterial({
      map: glow, color, size: size * SPRITE, transparent: true, opacity, depthWrite: false, blending: THREE.AdditiveBlending, fog: false,
    })));
    points.frustumCulled = false;
    scene.add(points);
    return points;
  };

  if (!home) scene.add(...skyDome(keep, colors, night, rand));
  const sea = theme.water === 'sea';
  const river = theme.water === 'river' && !home;
  const shoreAt = -HALF - STREET - 12;
  const riverAt = blockCenter(RIVER, 0).x;
  const coast = sea ? seaShape(keep, shoreAt, HALF + PITCH * 3, rand) : null;
  const wet = (x, z) => (sea && z < coast.edge(x)) || (river && Math.abs(x - riverAt) < BLOCK / 2 + 6);

  // Nobody lives where the water is, or at the foot of the landmark.
  const markAt = [river && /bridge|boat|ship/.test(theme.mark) ? riverAt : -HALF * 0.22, -HALF - (sea ? 82 : 92)];
  const outer = lastStreets({
    grid: GRID, rings: home ? 2 : 3, odds: home ? [1, 1, 1] : undefined, rand, at: (i, j) => blockCenter(i, j),
    keepOut: (i, j) => {
      const c = blockCenter(i, j);
      return (sea && j < 0) || (river && i === RIVER) || (Math.abs(c.x - markAt[0]) < 125 && j < 0 && j > -3);
    },
  });

  // The streets: one picture a block wide, laid under every block that is built on.
  const road = street();
  const ground = (() => {
    const [p, uv] = [[], []];
    const cells = [...outer.map((o) => [o.i, o.j])];
    for (let i = 0; i < GRID; i++) for (let j = 0; j < GRID; j++) if (!river || i !== RIVER) cells.push([i, j]);
    // The river is crossed by every street.
    if (river) for (let j = 0; j <= GRID; j++) cells.push([RIVER, j, true]);
    for (const [i, j, bridge] of cells) {
      const c = blockCenter(i, j);
      const [x0, x1] = [c.x - PITCH / 2, c.x + PITCH / 2];
      const [z0, z1] = [c.z - PITCH / 2, c.z + (bridge ? STREET - PITCH / 2 : PITCH / 2)];
      for (const [x, z] of [[x0, z1], [x1, z1], [x1, z0], [x0, z1], [x1, z0], [x0, z0]]) {
        p.push(x, bridge ? 0.7 : 0, z);
        uv.push((x + HALF) / PITCH, -(z + HALF) / PITCH);
      }
    }
    const geo = keep(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
    geo.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(p.length).map((_, i) => (i % 3 === 1 ? 1 : 0)), 3));
    geo.setAttribute('uv', new THREE.BufferAttribute(new Float32Array(uv), 2));
    return new THREE.Mesh(geo, keep(new THREE.MeshLambertMaterial({ map: road.t, color: night ? 0x8a84a8 : 0xffeed8, emissive: 0xffffff, emissiveMap: road.t, emissiveIntensity: night ? 0 : 0.22 })));
  })();
  ground.receiveShadow = true;
  scene.add(ground);

  /** A plane under everything, its picture `size` units wide. */
  const plane = (w, d, map, size, color, x, y, z) => {
    map.repeat.set(w / size, d / size);
    laid(keep(new THREE.PlaneGeometry(w, d).rotateX(-Math.PI / 2)), map, color, x, y, z);
  };
  const laid = (geo, map, color, x, y, z) => {
    const mesh = new THREE.Mesh(geo, keep(new THREE.MeshLambertMaterial({ map, color })));
    mesh.position.set(x, y, z);
    mesh.receiveShadow = true;
    scene.add(mesh);
  };
  const dry = theme.land !== undefined;
  const land = theme.snow ? 0xdfe8f4 : dry ? 0xe0a470 : night ? 0x5a6450 : 0x9cb45c;
  if (home) plane(5000, 5000, landPicture(keep, rand, false), 420, 0x2a2436, 0, -1.4, 0);
  else plane(4200, 4200, landPicture(keep, rand, !dry && !theme.snow), dry || theme.snow ? 420 : 640, land, 0, -1.4, 0);
  if (theme.water) {
    const blue = night ? 0x4a74b4 : when === 'dusk' ? 0x9a7890 : 0x64bcd0;
    if (sea) {
      laid(coast.geo, waterPicture(keep, rand), blue, 0, 0.1, 0);
      if (!home) shoreBand(kit, coast.line, theme.trees === 'palm' ? 26 : 9, theme.snow ? 0xd8e2ee : theme.trees === 'palm' ? 0xe0bc8a : 0x8a7f6e, 0.05);
      if (!home) shoreBand(kit, coast.line, 2.2, 0xe4eef0, 0.16);
      if (!home) boats(kit, [[-250, -330], [-30, -470], [170, -360], [300, -520], [60, -700], [-420, -600]].map(([x, z]) => [x + rand() * 60, z + rand() * 40]), night);
      // The lamps of the quay stand on their heads in the water.
      if (night) for (let x = -HALF - 150; x < HALF + 150; x += 21) kit.walls.light(x + rand() * 8, 0.5, shoreAt - 26 - rand() * 16, 5 + rand() * 3, 60 + rand() * 60, rand() < 0.8 ? 0xffa048 : 0xff5a8a, 0.3 + rand() * 0.25);
    }
    if (river) {
      plane(BLOCK + 12, 3600, waterPicture(keep, rand), 120, blue, riverAt, 0.25, 0);
      // Where the steamer turns, the river is wide.
      if (/boat|ship/.test(theme.mark)) laid(keep(new THREE.CircleGeometry(1, 28).rotateX(-Math.PI / 2).scale(105, 1, 52)), waterPicture(keep, rand), blue, markAt[0], 0.3, markAt[1] - 12);
      if (night) for (let z = -HALF; z < HALF; z += 27) for (const s of [-1, 1]) kit.walls.light(riverAt + s * (BLOCK / 2 - 2), 0.9, z + rand() * 12, 5, 34, 0xffa048, 0.35);
    }
  }

  // The places a player walks into stand low, on blocks of their own, with nothing tall in front.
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
    keep(new THREE.BoxGeometry(BLOCK, 1.2, BLOCK)), keep(new THREE.MeshLambertMaterial({ map: pavement().t })), GRID * GRID + outer.length,
  );
  keep(slabs);
  slabs.frustumCulled = false;
  slabs.receiveShadow = true;
  // The kerb of a block glows in the colour of its gang, and the pavement leans towards it. Grey is nobody's.
  if (!home) slabs.material.onBeforeCompile = (s) => {
    s.fragmentShader = s.fragmentShader.replace('#include <color_fragment>', `
      vec3 gang = vColor.rgb;
      float seat = step(0.001, abs(gang.r - gang.g) + abs(gang.g - gang.b));
      vec2 rim = abs(vMapUv - 0.5);
      float edge = seat * smoothstep(0.455, 0.47, max(rim.x, rim.y));
      diffuseColor.rgb *= mix(gang, mix(vec3(0.5), gang, 0.6), seat);`)
      .replace('#include <emissivemap_fragment>', `totalEmissiveRadiance += gang * edge * ${night ? '1.5' : '0.75'};`);
  };
  const plainSlab = new THREE.Color(home ? 0x9a94b4 : theme.snow ? 0xe4e4e4 : night ? 0xa4a4a4 : 0xcccccc);
  scene.add(slabs);
  const town = new Town(kit, theme, rand, night);
  for (let i = 0; i < GRID; i++) {
    for (let j = 0; j < GRID; j++) {
      if (theme.water === 'river' && i === RIVER && !home) continue;
      const k = districtOf(i, j);
      const crew = crews[seeds[k].crew] ?? crews[0];
      const c = blockCenter(i, j);
      const ink = new THREE.Color(crew.ink);
      const n = blocks.length;
      slabs.setMatrixAt(n, new THREE.Matrix4().makeTranslation(c.x, 0.6, c.z));
      // By day the pavement only leans towards the colour of the gang that runs the block.
      slabs.setColorAt(n, home ? plainSlab : ink);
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
        for (const s of [-1, 1]) town.tree(c.x + s * 17.5, c.z + 17, 0.75);
        if (site.kind !== 'boss') town.lamp(c.x + 17.5, c.z + 8, 6);
        blocks.push({ n, i, j, k, c, crew, site });
        continue;
      }
      // The tallest roof of a district carries the sign of its gang.
      town.mark = (h, x, y, z) => {
        const top = tallest.get(k);
        if (!top || top.h < h) tallest.set(k, { h, pos: new THREE.Vector3(x, y, z), crew });
      };
      const low = inFront(i, j);
      // Whatever stands in the mist, or behind the first rows, is drawn plainly.
      town.faint = home && (i < 1 || i > 7 || j < 2);
      const reach = home
        ? (j > 6 ? 13 : j === 6 ? 18 : low ? (i >= 6 ? 25 : 20) : [96, 66, 42, 34, 30, 26][j] * (0.85 + rand() * 0.3))
        : low ? 20 : 20 + centre ** (theme.tall > 1 ? 1.5 : 2) * (44 + worth * 66) * (0.5 + rand()) * (theme.tall ?? 1);
      if (rand() < 0.4) town.tree(c.x + BLOCK / 2 - 1, c.z + (rand() - 0.5) * 30, 0.7);
      town.fill(home ? HOME_KINDS[`${i},${j}`] : null, c, reach);
      blocks.push({ n, i, j, k, c, crew });
    }
  }
  town.mark = null;
  town.faint = false;
  town.far = true;
  outer.forEach((o, n) => {
    slabs.setMatrixAt(blocks.length + n, new THREE.Matrix4().makeTranslation(o.c.x, 0.6, o.c.z));
    slabs.setColorAt(blocks.length + n, plainSlab);
    lastBlock(town, o, theme.style === 'steel' ? 16 : 9);
  });
  town.far = false;
  slabs.count = blocks.length + outer.length;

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
  // A place wears its colour as a band around its block, and only a breath of it on the pavement.
  const frame = (() => {
    const [a, b] = [BLOCK / 2 + 1.4, BLOCK / 2 - 1.6];
    const [p, c] = [[], []];
    const quad = (list, alpha) => { for (const i of [0, 1, 2, 0, 2, 3]) { p.push(list[i][0], 0, list[i][1]); c.push(1, 1, 1, alpha); } };
    for (const [x0, x1, z0, z1, alpha] of [[-a, a, b, a, 1], [-a, a, -a, -b, 1], [-a, -b, -b, b, 1], [b, a, -b, b, 1], [-b, b, -b, b, 0.14]]) quad([[x0, z1], [x1, z1], [x1, z0], [x0, z0]], alpha);
    const geo = keep(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
    geo.setAttribute('color', new THREE.BufferAttribute(new Float32Array(c), 4));
    return geo;
  })();
  const padFor = (b, color, opacity) => {
    const pad = new THREE.Mesh(frame, new THREE.MeshBasicMaterial({ color, transparent: true, opacity, depthWrite: false, vertexColors: true }));
    pad.position.set(b.c.x, 1.45, b.c.z);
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

  const life = makeLife({ scene, keep, kit, rand, home, night, blocks, heat: data.heat ?? 0, makeGlows, half: HALF, grid: GRID, pitch: PITCH, block: BLOCK, street: STREET });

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

  if (!home) {
    landmark(kit, theme.mark, ...markAt, theme, data.name, town);
    hills(kit, theme, HALF, rand);
    const [e, s] = [HALF + 60, HALF + 40];
    highway(kit, [[e - 60, 20], [e + 120, 60], [e + 330, 10], [e + 620, 160], [e + 1000, 120]], night);
    highway(kit, [[70, s - 30], [60, s + 160], [-60, s + 380], [10, s + 700], [-90, s + 1050]], night);
    if (!river) highway(kit, [[-e + 60, -60], [-e - 130, -90], [-e - 380, 10], [-e - 700, -60], [-e - 1000, 60]], night);
  }
  // The trains pass behind the player's corners, on their way to somewhere else.
  const line = home ? 'rail' : theme.line;
  const trackAt = -HALF + (home ? 3 : 2) * PITCH - STREET / 2;
  const train = line && elevated(town, { x0: -HALF - PITCH * 3, x1: HALF + PITCH * 3, z: trackAt, far: home ? 0 : 420, rail: line === 'rail', stop: home ? 108 : 27 });
  let cars = null;
  if (train) {
    cars = train.walls.mesh(keep);
    cars.position.set(-30, train.y, train.z);
    scene.add(cars);
  }
  if (home) farSide({ keep, scene, rand, half: HALF });
  if (night) farLights({ keep, scene, glow, rand, from: home ? 285 : HALF + 90, to: 1250, wet, order: home ? 21 : 0, size: home ? 24 : 17 });
  scene.add(...kit.meshes(keep));
  // The shadows are drawn again when the walls arrive.
  const face = { fresh: true, ready: Promise.all([sheet(night), sheet(night, true), street(), pavement()].map((p) => p.ready)).then(() => { face.fresh = true; }) };

  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let placed = false;
  function update(time, delta) {
    const now = still ? 0 : time;
    const dt = still ? 0 : delta;
    if (still && placed) return;
    placed = true;
    life.update(now, dt);
    if (cars) {
      const end = HALF + PITCH * 3 + (home ? 0 : 360);
      cars.position.x = still ? -30 : cars.position.x + dt * 46 > end ? -end : cars.position.x + dt * 46;
    }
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
