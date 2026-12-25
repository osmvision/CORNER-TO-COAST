// A city at night, built from its id: blocks held by gangs, your corners, traffic, the law, the places you can walk into.
import * as THREE from 'three';
import { Kit, building, surroundings, themeOf } from '/js/skyline.js';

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

function windowTexture(rand, lit) {
  const t = canvasTexture(64, 64, (g) => {
    g.fillStyle = '#000';
    g.fillRect(0, 0, 64, 64);
    for (let y = 4; y < 64; y += 16) {
      for (let x = 4; x < 64; x += 16) {
        if (rand() > lit) continue;
        const warm = rand();
        g.fillStyle = warm < 0.7 ? '#ffcf7a' : warm < 0.9 ? '#fff2d8' : '#7fd8ff';
        g.fillRect(x, y, 8, 10);
      }
    }
  });
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.magFilter = THREE.NearestFilter;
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

function asphaltTexture() {
  const t = canvasTexture(PITCH * 2, PITCH * 2, (g, w) => {
    g.fillStyle = '#26262c';
    g.fillRect(0, 0, w, w);
    g.strokeStyle = 'rgba(232,179,48,0.6)';
    g.setLineDash([6, 8]);
    g.lineWidth = 1.2;
    for (const o of [BLOCK + STREET / 2, PITCH + BLOCK + STREET / 2]) {
      g.beginPath(); g.moveTo(o, 0); g.lineTo(o, w); g.stroke();
      g.beginPath(); g.moveTo(0, o); g.lineTo(w, o); g.stroke();
    }
  });
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(GRID / 2 + 2, GRID / 2 + 2);
  t.anisotropy = 8;
  return t;
}

const blockCenter = (i, j) => new THREE.Vector3(-HALF + i * PITCH + BLOCK / 2, 0, -HALF + j * PITCH + BLOCK / 2);

/** Boxes in one geometry: everything standing on the blocks is drawn in a handful of calls. */
function mergeBoxes(list) {
  const total = list.reduce((a, geo) => [a[0] + geo.attributes.position.count, a[1] + geo.index.count], [0, 0]);
  const out = new THREE.BufferGeometry();
  for (const [name, size] of [['position', 3], ['normal', 3], ['uv', 2]]) {
    const all = new Float32Array(total[0] * size);
    let o = 0;
    for (const geo of list) { all.set(geo.attributes[name].array, o); o += geo.attributes[name].array.length; }
    out.setAttribute(name, new THREE.BufferAttribute(all, size));
  }
  out.setAttribute('color', new THREE.BufferAttribute(new Float32Array(total[0] * 3), 3));
  const index = new Uint16Array(total[1]);
  let o = 0;
  let base = 0;
  for (const geo of list) {
    for (let i = 0; i < geo.index.count; i++) index[o++] = geo.index.array[i] + base;
    base += geo.attributes.position.count;
    geo.dispose();
  }
  out.setIndex(new THREE.BufferAttribute(index, 1));
  return out;
}

/** A point drawn as large as a sprite of the same size, for a camera of `FOV` degrees. */
const FOV = 40;
const SPRITE = 1 / Math.tan((FOV * Math.PI) / 360);

/**
 * data: {id, name, owner, ink, rivals: [{owner, ink}], heat, hour, mine, income,
 *        places: [{id, label, kind, icon, holder}] — the gang's four places, the boss's room, and at home the shop and the law,
 *        corners: [{id, district, label, holder, contested, take}], districts: [{id, name}]}
 *        — corners and districts only in the player's own city.
 * emblem(owner) gives a gang badge texture.
 */
export function buildCity(data, emblem) {
  const rand = rng(data.id);
  const scene = new THREE.Scene();
  const night = data.hour >= 19 || data.hour < 6;
  const theme = themeOf(data.id);
  const kit = new Kit();
  const sky = night ? 0x141a2c : data.hour < 9 || data.hour >= 17 ? 0x4a2f45 : 0x5f7590;
  scene.background = new THREE.Color(sky);
  scene.fog = new THREE.Fog(sky, 520, 1250);
  scene.add(new THREE.HemisphereLight(night ? 0x93a5d6 : 0xd6def0, 0x4a3b30, night ? 1.5 : 2));
  const moon = new THREE.DirectionalLight(night ? 0x9fb2ff : 0xffe2c0, night ? 1.5 : 2);
  moon.position.set(160, 400, 260);
  scene.add(moon);

  const disposables = [];
  const keep = (x) => { disposables.push(x); return x; };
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

  const ground = new THREE.Mesh(
    keep(new THREE.PlaneGeometry(PITCH * (GRID + 4), PITCH * (GRID + 4))),
    keep(new THREE.MeshLambertMaterial({ map: keep(asphaltTexture()) })),
  );
  ground.rotation.x = -Math.PI / 2;
  scene.add(ground);
  const flat = (w, d, color, x, y, z) => {
    const mesh = new THREE.Mesh(keep(new THREE.PlaneGeometry(w, d)), keep(new THREE.MeshBasicMaterial({ color })));
    mesh.rotation.x = -Math.PI / 2;
    mesh.position.set(x, y, z);
    scene.add(mesh);
  };
  const water = night ? 0x1d4668 : 0x3d7fa8;
  flat(3000, 3000, theme.land ?? (theme.snow ? 0x6a7486 : 0x29331f), 0, -2, 0);
  if (theme.water === 'sea') flat(3000, 1400, water, 0, 0.3, -HALF - 24 - 700);
  if (theme.water === 'river') {
    // The river takes a column of blocks; the streets cross it as bridges.
    for (let j = 0; j < GRID; j++) flat(BLOCK + 4, BLOCK + 2, water, blockCenter(RIVER, j).x, 0.5, blockCenter(RIVER, j).z);
    for (const z of [-1, 1]) flat(BLOCK + 4, 1000, water, blockCenter(RIVER, 0).x, 0.4, z * (HALF + 500));
  }

  // The places a player walks into stand low, on blocks of their own, with nothing tall in front.
  const lots = [];
  const jitter = () => Math.floor(rand() * 2);
  const sites = {
    s0: [1 - jitter(), 5 + jitter()], s1: [4 + jitter(), 6], s2: [6, 3 + jitter()], s3: [5 + jitter(), 0], boss: [3 + jitter(), 3],
    store: [3 + jitter(), 5], precinct: [0, 2 + jitter()],
  };
  const built = data.places.filter((p) => sites[p.id]);
  // Ships unload by the water.
  const dock = built.find((p) => p.kind === 'docks');
  if (dock && theme.water) {
    const wet = theme.water === 'sea' ? [5, 0] : [RIVER + 1, 1];
    const other = Object.keys(sites).find((k) => sites[k][0] === wet[0] && sites[k][1] === wet[1]);
    if (other && other !== dock.id) sites[other] = sites[dock.id];
    sites[dock.id] = wet;
  }
  const siteOf = (i, j) => built.find((p) => sites[p.id][0] === i && sites[p.id][1] === j);
  const inFront = (i, j) => built.some((p) => {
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

  const windows = [0.35, 0.5, 0.25, 0.6].map((lit) => keep(windowTexture(rand, night ? lit : lit * 0.3)));
  const worth = Math.min(data.income ?? 2000, 4800) / 4800;
  const blocks = [];
  const tallest = new Map();
  // One instanced slab per block, and one mesh of towers per window pattern.
  const slabs = new THREE.InstancedMesh(
    keep(new THREE.BoxGeometry(BLOCK, 1.2, BLOCK)), keep(new THREE.MeshLambertMaterial()), GRID * GRID,
  );
  keep(slabs);
  slabs.frustumCulled = false;
  // The ground of a gang glows a little in its own colour.
  slabs.material.onBeforeCompile = (s) => {
    s.fragmentShader = s.fragmentShader.replace('#include <emissivemap_fragment>',
      'totalEmissiveRadiance += diffuseColor.rgb * 0.46;');
  };
  scene.add(slabs);
  const heaps = windows.map(() => []);
  for (let i = 0; i < GRID; i++) {
    for (let j = 0; j < GRID; j++) {
      if (theme.water === 'river' && i === RIVER) continue;
      const k = districtOf(i, j);
      const crew = crews[seeds[k].crew] ?? crews[0];
      const c = blockCenter(i, j);
      const ink = new THREE.Color(crew.ink);
      const n = blocks.length;
      slabs.setMatrixAt(n, new THREE.Matrix4().makeTranslation(c.x, 0.6, c.z));
      slabs.setColorAt(n, ink.multiplyScalar(0.45));
      const towers = [];

      const centre = 1 - Math.min(1, Math.hypot(i - GRID / 2 + 0.5, j - GRID / 2 + 0.5) / (GRID * 0.6));
      const site = siteOf(i, j);
      if (site) {
        building(kit, site.kind, c.x, c.z);
        blocks.push({ n, i, j, k, c, crew, towers, site });
        continue;
      }
      if (rand() < 0.55) lots.push([c.x + BLOCK / 2 - 1, c.z + (rand() - 0.5) * 30], [c.x + (rand() - 0.5) * 30, c.z + BLOCK / 2 - 1]);
      const plots = rand() < 0.35 ? [[0, 0, 1, 1]] : [[0, 0, 0.5, 0.5], [0.5, 0, 0.5, 0.5], [0, 0.5, 0.5, 0.5], [0.5, 0.5, 0.5, 0.5]];
      const low = inFront(i, j);
      for (const [lx, lz, lw, ld] of plots) {
        if (plots.length > 1 && rand() < 0.15) continue;
        const w = BLOCK * lw - 4;
        const d = BLOCK * ld - 4;
        const tall = 8 + rand() * 18 + centre * centre * (30 + worth * 110) * (0.5 + rand()) * (theme.tall ?? 1);
        const h = low ? Math.min(tall, 9 + rand() * 6) : tall;
        const geo = new THREE.BoxGeometry(w, h, d);
        const uv = geo.attributes.uv;
        const norm = geo.attributes.normal;
        for (let v = 0; v < uv.count; v++) {
          const side = Math.abs(norm.getY(v)) < 0.5;
          const across = Math.abs(norm.getX(v)) > 0.5 ? d : w;
          uv.setXY(v, side ? uv.getX(v) * across / 16 : 0, side ? uv.getY(v) * h / 16 : 0);
        }
        const wall = new THREE.Color(theme.walls[Math.floor(rand() * theme.walls.length)]).multiplyScalar(0.32 + rand() * 0.3);
        const heap = Math.floor(rand() * windows.length);
        const pos = new THREE.Vector3(c.x - BLOCK / 2 + BLOCK * (lx + lw / 2), 1.2 + h / 2, c.z - BLOCK / 2 + BLOCK * (lz + ld / 2));
        geo.translate(pos.x, pos.y, pos.z);
        // Every box has 24 corners, so its place in the heap says where its colours are.
        towers.push({ heap, at: heaps[heap].push(geo) - 1, color: wall });
        const top = tallest.get(k);
        if (!top || top.h < h) tallest.set(k, { h, pos: pos.setY(1.2 + h), crew });
      }
      blocks.push({ n, i, j, k, c, crew, towers });
    }
  }
  slabs.count = blocks.length;
  const walls = heaps.map((list, k) => {
    if (!list.length) return null;
    const mesh = new THREE.Mesh(keep(mergeBoxes(list)), keep(new THREE.MeshLambertMaterial({
      vertexColors: true, emissive: 0xffffff, emissiveMap: windows[k], emissiveIntensity: 0.9,
    })));
    scene.add(mesh);
    return mesh.geometry.attributes.color;
  });
  const paintTower = (tower, color) => {
    const at = walls[tower.heap];
    for (let v = tower.at * 24; v < tower.at * 24 + 24; v++) at.setXYZ(v, color.r, color.g, color.b);
    at.needsUpdate = true;
  };
  for (const b of blocks) for (const w of b.towers) paintTower(w, w.color);

  // A neon gang sign on the tallest roof of every district.
  const signs = [];
  for (const { h, pos, crew } of tallest.values()) {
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

  // The named corners of the neighbourhood, each on its own block, coloured by who holds it.
  // Cities that are not the player's keep the old look: a few red pads for their corners.
  const free = blocks.filter((b) => !b.site);
  const home = free.filter((b) => b.crew === crews[0]).sort((a, b) => a.c.length() - b.c.length());
  const byDistance = [...free].sort((a, b) => a.c.length() - b.c.length());
  const anchor = home[Math.floor(home.length * 0.3)] ?? byDistance[10];
  const nearest = (b) => [...free].sort((x, y) => x.c.distanceTo(b.c) - y.c.distanceTo(b.c));
  const rivalGround = free.filter((b) => b.crew !== crews[0]).sort((a, b) => a.c.length() - b.c.length());
  const pools = {
    laundry: nearest(anchor),
    avenue: home,
    yards: rivalGround.length ? rivalGround : [...byDistance].reverse(),
  };
  const used = new Set();
  const claim = (list) => {
    const b = (list ?? byDistance).find((x) => !used.has(x)) ?? byDistance.find((x) => !used.has(x));
    used.add(b);
    return b;
  };
  const inkOf = (holder) => ({
    you: new THREE.Color(RED),
    owner: new THREE.Color(data.old_ink ?? crews[0].ink),
    rival: new THREE.Color(crews[1]?.ink ?? 0x777777),
    open: new THREE.Color(0xf6f1e3),
  })[holder] ?? new THREE.Color(0xf6f1e3);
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
  if (named.length) {
    for (const c of named) {
      const b = claim(pools[c.district]);
      if (!b) continue;
      const { pad, beam } = padFor(b, inkOf(c.holder), 0.4);
      corners.push({ ...c, pad, beam, b, pos: new THREE.Vector3(b.c.x + BLOCK / 2 - 6, 4, b.c.z + BLOCK / 2 - 6) });
    }
  }
  // Provinces: in the player's own city the named districts are drawn on the ground as land
  // coloured by whoever holds most of their corners, with borders and their names, like the
  // provinces of a strategy map. District control comes from the corners, never on its own.
  const names = [];
  const provinces = (() => {
    const list = (data.districts ?? []).map((d) => {
      const own = corners.filter((c) => c.district === d.id);
      if (!own.length) return null;
      const x = own.reduce((a, c) => a + c.b.c.x, 0) / own.length;
      const z = own.reduce((a, c) => a + c.b.c.z, 0) / own.length;
      return { ...d, x, z, corners: own };
    }).filter(Boolean);
    if (!list.length) return null;
    const S = PITCH * (GRID + 4);
    const R = 512;
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = R;
    const tex = keep(new THREE.CanvasTexture(canvas));
    tex.colorSpace = THREE.SRGBColorSpace;
    tex.anisotropy = 8;
    const plane = new THREE.Mesh(
      keep(new THREE.PlaneGeometry(S, S)),
      keep(new THREE.MeshBasicMaterial({ map: tex, transparent: true, depthWrite: false })),
    );
    plane.rotation.x = -Math.PI / 2;
    plane.position.y = 1.35;
    plane.renderOrder = 1;
    scene.add(plane);
    // Each pixel goes to the nearest district within reach of it; the rest of the city stays bare.
    const reach = PITCH * 1.9;
    const id = new Int8Array(R * R).fill(-1);
    for (let py = 0; py < R; py++) {
      for (let px = 0; px < R; px++) {
        const x = ((px + 0.5) / R) * S - S / 2;
        const z = ((py + 0.5) / R) * S - S / 2;
        const wx = x + Math.sin(z * 0.045) * 7;
        const wz = z + Math.sin(x * 0.05) * 7;
        let best = -1;
        let bd = reach * reach;
        for (let k = 0; k < list.length; k++) {
          const dd = (wx - list[k].x) ** 2 + (wz - list[k].z) ** 2;
          if (dd < bd) { bd = dd; best = k; }
        }
        id[py * R + px] = best;
      }
    }
    // Borders never move: 1 where a district ends, 2 where it meets another.
    const rim = new Uint8Array(R * R);
    const around = [2, -2, 2 * R, -2 * R, 1, -1, R, -R];
    for (let y = 2; y < R - 2; y++) {
      for (let x = 2; x < R - 2; x++) {
        const i = y * R + x;
        if (id[i] < 0) continue;
        for (let n = 0; n < 8 && rim[i] < 2; n++) {
          const o = id[i + around[n]];
          if (o !== id[i]) rim[i] = o < 0 ? 1 : 2;
        }
      }
    }
    // The blocks of each district take its colour, and its name floats above the roofs.
    const at = (x, z) => id[Math.min(R - 1, Math.max(0, Math.floor(((z + S / 2) / S) * R))) * R +
      Math.min(R - 1, Math.max(0, Math.floor(((x + S / 2) / S) * R)))];
    for (const b of blocks) b.province = at(b.c.x, b.c.z);
    for (const d of list) {
      const t = keep(new THREE.CanvasTexture(document.createElement('canvas')));
      const c = t.image;
      c.width = 1024; c.height = 80;
      const g = c.getContext('2d');
      g.font = '800 44px "Libre Franklin", "Helvetica Neue", sans-serif';
      g.textAlign = 'center';
      g.textBaseline = 'middle';
      if ('letterSpacing' in g) g.letterSpacing = '8px';
      g.lineWidth = 9;
      g.strokeStyle = 'rgba(15, 14, 13, 0.9)';
      g.strokeText(d.name.toUpperCase(), 512, 42);
      g.fillStyle = '#f6f1e3';
      g.fillText(d.name.toUpperCase(), 512, 42);
      t.colorSpace = THREE.SRGBColorSpace;
      const sprite = new THREE.Sprite(keep(new THREE.SpriteMaterial({ map: t, transparent: true, depthTest: false })));
      sprite.scale.set(300, 23.4, 1);
      sprite.position.set(d.x, 95, d.z);
      sprite.renderOrder = 8;
      scene.add(sprite);
      // The map decides whether there is room for it, and at what height.
      names.push({
        pos: new THREE.Vector3(d.x, 95, d.z), lift: 24, w: 0, h: 0, at: -1, since: 0, on: false, seen: false,
        wide: ((g.measureText(d.name.toUpperCase()).width + 12) / 1024) * 300, high: 16,
        show(on, up, aside) { sprite.visible = on; sprite.position.y = 95 + up * 24; sprite.center.x = 0.5 - (aside * this.wide) / 300; },
      });
    }
    return { list, canvas, tex, id, rim, R };
  })();

  function paintProvinces() {
    if (!provinces) return;
    const { list, canvas, tex, id, rim, R } = provinces;
    const g = canvas.getContext('2d');
    const colors = list.map((d) => {
      const tally = new Map();
      for (const c of d.corners) tally.set(c.holder, (tally.get(c.holder) ?? 0) + 1);
      d.holder = [...tally].sort((a, b) => b[1] - a[1])[0][0];
      d.contested = d.corners.some((c) => c.contested);
      const top = Math.max(1, ...corners.map((c) => c.take ?? 0));
      const take = d.corners.reduce((a, c) => a + (c.take ?? 0), 0) / d.corners.length;
      const col = mode === 'money' ? GOLDEN.clone().lerp(GREY, 1 - take / top)
        : mode === 'pressure' ? (d.contested ? new THREE.Color(RED) : GREY)
        : inkOf(d.holder);
      return [col.r * 255, col.g * 255, col.b * 255];
    });
    const img = g.createImageData(R, R);
    const px = img.data;
    for (let y = 0; y < R; y++) {
      for (let x = 0; x < R; x++) {
        const i = y * R + x;
        const k = id[i];
        if (k < 0) continue;
        const edge = rim[i];
        let c = colors[k];
        let a = 125;
        if (edge === 2) { c = DARK; a = 255; }
        else if (edge === 1) { c = LIGHT; a = 235; }
        else if (list[k].contested && (x + y) % 14 < 4) { c = HATCH; a = 190; }
        px[i * 4] = c[0];
        px[i * 4 + 1] = c[1];
        px[i * 4 + 2] = c[2];
        px[i * 4 + 3] = a;
      }
    }
    g.putImageData(img, 0, 0);
    tex.needsUpdate = true;
    for (const b of blocks) {
      if (b.province < 0) continue;
      const col = new THREE.Color(colors[b.province][0] / 255, colors[b.province][1] / 255, colors[b.province][2] / 255);
      slabs.setColorAt(b.n, tint.copy(col).multiplyScalar(0.8));
      tint.copy(col).multiplyScalar(0.42);
      for (const w of b.towers) paintTower(w, tint);
    }
    slabs.instanceColor.needsUpdate = true;
  }

  function setCorners(list) {
    for (const c of corners) {
      const now = list.find((x) => x.id === c.id);
      if (!now) continue;
      c.holder = now.holder;
      c.contested = now.contested;
      c.label = now.label;
      c.take = now.take;
    }
    paint();
  }
  // Map modes. control: holder colours. pressure: only contested corners light up.
  // money: gold, brighter the more a corner pays each week.
  let mode = 'control';
  const tint = new THREE.Color();
  const [DARK, LIGHT, HATCH] = [[20, 17, 14], [246, 241, 227], [224, 38, 29]];
  const GREY = new THREE.Color(0x8c8372);
  const GOLDEN = new THREE.Color(0xe8b330);
  let painted = '';
  function paint() {
    // The page sends corners and mode after every action; most change nothing here.
    const key = mode + JSON.stringify(corners.map((c) => [c.holder, c.contested, c.take]));
    if (key === painted) return;
    painted = key;
    const top = Math.max(1, ...corners.map((c) => c.take ?? 0));
    for (const c of corners) {
      const color = mode === 'money' ? GOLDEN.clone().lerp(GREY, 1 - (c.take ?? 0) / top)
        : mode === 'pressure' ? (c.contested ? new THREE.Color(RED) : GREY)
        : inkOf(c.holder);
      c.pad.material.color.copy(color);
      c.beam.material.color.copy(color);
    }
    paintProvinces();
  }
  function setMode(m) {
    mode = m;
    paint();
  }
  setCorners(named);

  // Street lamps at the crossings.
  const lamps = [];
  for (let i = 0; i <= GRID; i++) {
    for (let j = 0; j <= GRID; j++) {
      if (rand() < 0.35) continue;
      lamps.push(-HALF - STREET / 2 + i * PITCH, 7, -HALF - STREET / 2 + j * PITCH);
    }
  }

  makeGlows(lamps, night ? 0xffb760 : 0xffe9c8, night ? 26 : 12, night ? 0.55 : 0.25);

  // Traffic, and the law in proportion to the heat.
  const carGeo = keep(new THREE.BoxGeometry(3, 2, 6));
  const cars = [];
  const cops = Math.min(8, 1 + Math.floor((data.heat ?? 0) / 12));
  const lanes = GRID + 1;
  const bodies = new THREE.InstancedMesh(carGeo, keep(new THREE.MeshLambertMaterial()), 22 + cops);
  keep(bodies);
  bodies.frustumCulled = false;
  scene.add(bodies);
  for (let n = 0; n < 22 + cops; n++) {
    const cop = n < cops;
    const alongX = rand() < 0.5;
    const lane = Math.floor(rand() * lanes);
    const dir = rand() < 0.5 ? 1 : -1;
    bodies.setColorAt(n, cop ? new THREE.Color(0xe8e4da) : new THREE.Color().setHSL(rand(), 0.4, 0.3));
    const turn = alongX ? (dir > 0 ? Math.PI / 2 : -Math.PI / 2) : (dir > 0 ? 0 : Math.PI);
    cars.push({
      alongX, dir, sin: Math.sin(turn), cos: Math.cos(turn), body: new THREE.Matrix4().makeRotationY(turn),
      offset: -HALF - STREET / 2 + lane * PITCH + (dir > 0 ? 3 : -3),
      t: rand() * (HALF * 2 + 80) - HALF - 40,
      speed: (cop ? 70 : 30 + rand() * 30),
    });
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
    return p;
  });
  const placeInk = (p) => (p.holder === 'you' ? new THREE.Color(RED) : new THREE.Color(data.old_ink ?? crews[0].ink).lerp(new THREE.Color(0xffffff), 0.25));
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
  const precinctLamp = makeGlow(0x2a6bff, 40, 0.9);
  precinctLamp.visible = !!law;
  if (law) precinctLamp.position.copy(law.b.c).setY(18);
  scene.add(precinctLamp);

  surroundings(kit, theme, { half: HALF, name: data.name, rand, lots });
  scene.add(...kit.meshes(keep));

  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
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
      bodies.setMatrixAt(n, c.body.setPosition(x, 1.4, z));
      for (const [cloud, side, up, ahead] of lights) {
        const at = cloud.geometry.attributes.position;
        if (n < at.count) at.setXYZ(n, x + side * c.cos + ahead * c.sin, up, z - side * c.sin + ahead * c.cos);
      }
    }
    bodies.instanceMatrix.needsUpdate = true;
    for (const l of lights) l[0].geometry.attributes.position.needsUpdate = true;
    const on = Math.floor(now / 180) % 2 === 0;
    lights[2][0].material.opacity = on ? 1 : 0.15;
    lights[3][0].material.opacity = on ? 0.15 : 1;
    for (const s of signs) {
      const buzz = Math.sin(now / 90 + s.phase) > 0.96 ? 0.35 : 1;
      s.halo.material.opacity = 0.55 * buzz;
    }
    const beat = 0.6 + Math.sin(now / 260) * 0.3;
    for (const c of corners) {
      const mine = c.holder === 'you';
      if (mode === 'pressure') {
        c.pad.material.opacity = c.contested ? 0.3 + beat * 0.4 : 0.18;
        c.beam.visible = !!c.contested;
      } else if (mode === 'money') {
        c.pad.material.opacity = mine ? 0.6 : 0.35;
        c.beam.visible = mine;
      } else {
        c.pad.material.opacity = mine ? 0.35 + beat * 0.3 : c.contested ? 0.2 + beat * 0.3 : 0.32;
        c.beam.visible = mine || c.contested;
      }
    }
    for (const p of places) {
      if (!p.pad) continue;
      p.pad.material.opacity = p.holder === 'you' ? 0.6 + beat * 0.4 : 0.7;
      p.beam.material.opacity = p.holder === 'you' ? 0.9 : 0.5;
    }
    precinctLamp.material.opacity = 0.5 + Math.abs(Math.sin(now / 400)) * 0.5;
  }

  function dispose() {
    for (const d of disposables) d.dispose();
    for (const c of [...corners, ...places.filter((p) => p.pad)]) {
      c.pad.material.dispose();
      c.beam.material.dispose();
    }
  }

  const cornerPins = corners.filter((c) => c.id);
  return { scene, places, names, corners: cornerPins, setCorners, setPlaces, setMode, update, dispose, radius: HALF };
}
