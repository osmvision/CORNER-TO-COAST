// The player's own streets, as the home view draws them: nine corners in three rows, each with a
// building of its own on ground the colour of whoever holds it, the name of the street painted on
// the asphalt, and the rest of the city in the mist until the player has a name there.
import * as THREE from 'three';
import { pavement } from '/js/brick.js';
import { PAINTS, building } from '/js/skyline.js';

/** The daylight of the home view: printed on the same paper as the map of the country. */
export const DAY = { mist: 0xd9cfb8, road: '#8b8576', line: 'rgba(246,241,227,0.75)', kerb: 0xbdb39d, land: 0xb9b493 };

/** Where each corner stands on the city's grid, [column, row]; the eye looks from the high rows. */
export const CORNERS_AT = {
  dock9: [3, 3], barber: [4, 3], overpass: [5, 3],
  goldstar: [3, 4], rialto: [4, 4], cabstand: [5, 4],
  stoop: [3, 5], kim: [4, 5], shelter: [5, 5],
};
/** Pops's store and the precinct stand at the foot of the streets; the gang's places around them. */
export const PLACES_AT = {
  store: [3, 6], precinct: [5, 6], s0: [1, 5], s1: [7, 5], s2: [6, 1], s3: [3, 0], boss: [4, 1],
};
export const SUDS_AT = [4, 6];
/** Blocks in front of the streets, or beside them, stay low: nothing hides a corner. */
export const lowAt = (i, j) => j >= 6 || (j >= 3 && i >= 2);

/** What stands on a corner, at the back of its block: the front is left to its name. */
export function cornerBuilding(kit, id, x, z) {
  if (id !== 'overpass') z += 3;
  const y = 1.6;
  const w = kit.walls;
  const box = (bw, h, d, c, dx, dy, dz, lit) => kit.box(bw, h, d, c, x + dx, y + dy, z + dz, lit);
  const post = (r1, r2, h, c, dx, dy, dz, lit, n) => kit.post(r1, r2, h, c, x + dx, y + dy, z + dz, lit, n);
  const house = (name, bw, d, dx, dz, more) => w.house(name, bw, d, x + dx, y, z + dz, more);
  const sign = (name, bw, dx, dy, dz) => w.sign(name, bw, x + dx, y + dy, z + dz);
  const prop = (name, dx, dz, turn, scale, tint) => kit.prop(name, x + dx, y, z + dz, turn, scale, tint);
  const stone = (bw, h, d, dx, dy, dz, tint) => w.box(bw, h, d, x + dx, y + dy, z + dz, { front: 'm_concrete', top: 'm_concrete', tint });
  const make = {
    // Three brownstones and the steps where the dice roll.
    stoop() {
      [['brown1', -12, 0], ['brown2', 0, 3.9], ['brown3', 12, -3.9]].forEach(([name, dx, door]) => {
        stone(11.8, 2.2, 15.6, dx, 0, -6, 0xb9a48c);
        w.house(name, 11.8, 15, x + dx, y + 2.2, z - 6);
        for (let i = 0; i < 4; i++) stone(4.6, 2.2 - i * 0.55, 1.3, dx + door, 0, 2.3 + i * 1.3, 0xfff0d8);
        for (const s of [-2.5, 2.5]) for (const [h, dz] of [[3.6, 2.4], [2.9, 4.2], [2.2, 6]]) { box(0.35, h, 0.35, 0x4a3f38, dx + door + s, 0, dz); box(0.35, 0.3, 2, 0x4a3f38, dx + door + s, h - 0.3, dz + 0.7); }
      });
      prop('tree1', -17, 9, 1, 0.8);
      prop('firehydrant', 7, 10, 0);
    },
    kim() {
      const h = house('grocery', 32, 16, 0, -6);
      sign('s_kim', 24, 0, h * 0.45, 2.6);
      w.awning('aw_green', 30, 5, 2, x, y + h * 0.44, z + 2);
      [0xc9402f, 0xe0a52e, 0x7a9f3f, 0xd9782a, 0x8a4a7a, 0xc9402f, 0x7a9f3f].forEach((c, i) => {
        if (i === 4) return;
        box(3, 1.5, 2.4, 0x9a774a, -13 + i * 4.3, 0, 8);
        box(2.6, 0.7, 2, c, -13 + i * 4.3, 1.5, 8);
      });
      prop('watertower', -8, -9, 0.4, 0.9);
    },
    // A bus at its shelter, the pay phone, and the big board over the roofs.
    shelter() {
      const h = house('f_low', 26, 13, -5, -9);
      for (const dx of [-9, -1]) box(0.5, 2, 0.5, 0x3a3631, dx, h, -4);
      sign('s_board', 15, -5, h + 1, -3.4);
      house('f_tan', 11, 13, 14, -9);
      w.box(26, 7.4, 6.4, x - 6, y + 0.6, z + 6, { front: 's_bus', side: 's_busfront', top: 'm_white', tint: 0xffffff, roof: 0.86 });
      for (const dx of [10, 18]) post(0.25, 0.25, 6.4, 0x3a3f45, dx, 0, 8);
      box(9.4, 0.5, 4.4, 0x3a3f45, 14, 6.4, 7.4);
      box(7, 0.8, 1.6, 0x8a5a36, 14, 1.4, 6);
      box(2, 5.6, 2, 0x2a6f9c, 17.6, 0, 12);
      box(2.1, 1, 2.1, 0xffcf7a, 17.6, 5.6, 12, true);
    },
    goldstar() {
      building(kit, 'pawn', x, z, y);
      prop('sedan', 8, 12, Math.PI / 2, 1, PAINTS[4]);
    },
    // The marquee, its bulbs, and the sign one letter wide.
    rialto() {
      const h = house('cinema', 34, 17, 0, -7);
      w.box(26, 5.7, 6, x + 2, y + 6.4, z + 4.4, { front: 's_marquee', side: 's_marqside', top: 'm_white', roof: 0.55 });
      for (let i = 0; i < 12; i++) box(0.7, 0.4, 0.7, 0xffe9a8, -9.6 + i * 2.1, 6, 6.6, true);
      w.box(5, 21, 1.6, x - 13.4, y + 8, z + 3, { front: 's_blade', side: 'm_white', top: 'm_white', roof: 0.5 });
      box(9, 0.25, 9, 0x9c1f2e, 2, 0, 7);
      prop('watertower', 9, -10, 0.4, 0.8);
      return h;
    },
    cabstand() {
      const h = house('garage', 34, 15, 0, -8);
      sign('s_cab', 22, -5.5, h, -1);
      [[-13, 0.12], [-6.4, 0.12], [0.4, 0.12], [7.4, 0.12]].forEach(([dx, t]) => prop('taxi', dx, 7, t));
      prop('taxi', 14, 9, -0.5);
    },
    dock9() {
      building(kit, 'docks', x, z, y);
    },
    barber() {
      const h = house('barber', 16, 16, -10, -6);
      sign('s_barber', 13, -10, h * 0.45, 2.6);
      house('f_tene', 15, 16, 6.4, -6);
      for (let i = 0; i < 6; i++) post(0.8, 0.8, 1, [0xd9342a, 0xffffff, 0x2a5fbf][i % 3], -1.4, 1.6 + i, 3.4, true, 10);
      post(1, 0.7, 0.8, 0xe8b330, -1.4, 7.6, 3.4);
      prop('stationwagon', -8, 12, Math.PI / 2);
      prop('tree0', 17, 8, 2, 0.8);
    },
    // The interchange on its columns, cars on it, the fire and the tents below.
    overpass() {
      for (const dx of [-15, 0, 15]) for (const dz of [-11, -1]) stone(2.6, 11, 2.6, dx, 0, dz, 0xb8ac9c);
      stone(54, 2, 15, 0, 11, -6, 0xc8bcaa);
      for (const dz of [-13.2, 1.2]) stone(54, 1.8, 0.7, 0, 13, dz, 0xe6dac8);
      for (let i = 0; i < 8; i++) box(3.4, 0.1, 0.5, 0xe8b330, -23 + i * 6.6, 13, -6);
      kit.prop('sedan', x - 9, y + 13, z - 9.6, Math.PI / 2, 1, PAINTS[0]);
      kit.prop('stationwagon', x + 10, y + 13, z - 2.6, -Math.PI / 2);
      kit.prop('sedan', x + 18, y + 13, z - 9.6, Math.PI / 2, 1, PAINTS[2]);
      for (const [dx, c] of [[-12, 0x5f7a5a], [11, 0xa8763f]]) kit.add(new THREE.ConeGeometry(4.6, 5.4, 4).rotateY(Math.PI / 4), c, x + dx, y + 2.7, z + 8);
      post(1.1, 1.1, 2, 0x4a3b32, 0, 0, 8);
      post(1, 0.2, 2.6, 0xff8a2a, 0, 2, 8, true, 6);
      prop('dumpster', 17, 10, 0.4);
    },
  };
  make[id]?.();
}

function canvasOf(w, h) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  return [c, t];
}

/** Mist with a hole in it, clear up to `from` and thick past `to`; its edge is torn like a bank of fog. */
function mistTexture(from, to) {
  const [c, t] = canvasOf(256, 256);
  const g = c.getContext('2d');
  const img = g.createImageData(256, 256);
  const tone = new THREE.Color(DAY.mist).convertLinearToSRGB();
  // Three waves of different lengths stand in for noise; the mist needs no more.
  const wave = (x, y) => (Math.sin(x * 0.05 + y * 0.021) + Math.sin(y * 0.063 - x * 0.017 + 2) + Math.sin((x + y) * 0.037 + 4)) / 3;
  for (let y = 0; y < 256; y++) {
    for (let x = 0; x < 256; x++) {
      const dx = (x - 128) / 128;
      const dy = (y - 128) / 128;
      const far = Math.max(Math.hypot(dx, dy) * 0.94, Math.max(Math.abs(dx), Math.abs(dy))) + wave(x, y) * 0.035;
      const a = THREE.MathUtils.smoothstep(far, from, to);
      const i = (y * 256 + x) * 4;
      img.data[i] = tone.r * 255; img.data[i + 1] = tone.g * 255; img.data[i + 2] = tone.b * 255;
      img.data[i + 3] = a * 248;
    }
  }
  g.putImageData(img, 0, 0);
  return t;
}

/**
 * Everything that changes on the streets. `corners`: [{id, district, label, holder, who, ink,
 * contested, take, next, pos, b}], b.c the middle of the block. `emblem(owner)` gives a gang's logo.
 */
export function dressHome({ scene, keep, corners, districts, block, street }) {
  const flat = (w, d, mat, x, y, z, order = 0) => {
    const mesh = new THREE.Mesh(keep(new THREE.PlaneGeometry(w, d)), keep(mat));
    mesh.rotation.x = -Math.PI / 2;
    mesh.position.set(x, y, z);
    mesh.renderOrder = order;
    scene.add(mesh);
    return mesh;
  };
  // A block that belongs to somebody: its kerb in the colour of the gang, its pavement stained with it.
  const kerb = keep(new THREE.BoxGeometry(block + 3, 1.6, block + 3));
  const ground = keep(new THREE.PlaneGeometry(block - 1.5, block - 1.5).rotateX(-Math.PI / 2));
  const paving = pavement().t;
  const WHITE = new THREE.Color(0xffffff);
  // The top of the pole; it stands far enough forward to leave the street's name behind it free.
  const TOP = 17;
  const cloth = keep(new THREE.PlaneGeometry(16, 11).rotateX(-0.6).translate(-8, 0, 0));
  const pole = keep(new THREE.CylinderGeometry(0.45, 0.45, 22, 6).translate(0, 11, 0));
  const steel = keep(new THREE.MeshBasicMaterial({ color: 0x3a3631 }));

  // A flag for each holder: their colour and the first letter of their name.
  const flags = new Map();
  function flagOf(c) {
    const key = `${c.ink}|${c.who}`;
    if (flags.has(key)) return flags.get(key);
    const [cv, t] = canvasOf(96, 64);
    const g = cv.getContext('2d');
    g.fillStyle = '#f6f1e3'; g.fillRect(0, 0, 96, 64);
    g.fillStyle = c.ink; g.fillRect(4, 4, 88, 56);
    g.fillStyle = '#f6f1e3';
    g.font = '900 46px Georgia, serif';
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    g.fillText([...c.who.replace(/^(the|les|le|la|l')\s*/i, '')][0]?.toUpperCase() ?? '', 48, 35);
    const mat = keep(new THREE.MeshBasicMaterial({ map: keep(t), side: THREE.DoubleSide }));
    flags.set(key, mat);
    return mat;
  }

  const tint = new THREE.Color();
  const GOLDEN = new THREE.Color(0xe8b330);
  const GREY = new THREE.Color(0xa9a08d);
  let mode = 'control';
  const colorOf = (c) => {
    if (mode === 'pressure') return tint.set(c.contested ? 0xe0261d : 0xa9a08d);
    if (mode === 'money') {
      const top = Math.max(1, ...corners.map((x) => x.take ?? 0));
      return tint.copy(GREY).lerp(GOLDEN, (c.take ?? 0) / top);
    }
    return tint.set(c.ink);
  };

  for (const c of corners) {
    const { x, z } = c.b.c;
    c.kerb = new THREE.Mesh(kerb, keep(new THREE.MeshLambertMaterial({ emissive: 0xffffff, emissiveIntensity: 0.25 })));
    c.kerb.position.set(x, 0.8, z);
    c.pad = new THREE.Mesh(ground, keep(new THREE.MeshLambertMaterial({ map: paving })));
    c.pad.position.set(x, 1.64, z);
    c.kerb.receiveShadow = c.pad.receiveShadow = true;
    scene.add(c.kerb);
    scene.add(c.pad);
    // Fresh paint spreading from the middle when the corner changes hands.
    c.wash = flat(block + 1, block + 1, new THREE.MeshBasicMaterial({ transparent: true, depthWrite: false }), x, 1.78, z, 1);
    c.wash.visible = false;
    c.mast = new THREE.Group();
    c.mast.position.set(x + block / 2 - 4, 1.6, z - 2);
    c.cloth = new THREE.Mesh(cloth, steel);
    c.cloth.position.set(-0.4, TOP, 0);
    c.mast.add(new THREE.Mesh(pole, steel), c.cloth);
    scene.add(c.mast);
    c.shown = null;
  }

  // Street names on the asphalt in front of each row.
  const signs = (districts ?? []).map((d) => {
    const own = corners.filter((c) => c.district === d.id);
    if (!own.length) return null;
    const [cv, t] = canvasOf(1024, 84);
    const x = own.reduce((a, c) => a + c.b.c.x, 0) / own.length;
    const z = Math.max(...own.map((c) => c.b.c.z)) + block / 2 + street / 2 + 5;
    flat(118, 9.7, new THREE.MeshBasicMaterial({ map: keep(t), transparent: true, depthWrite: false, depthTest: false }), x, 0.4, z, 3);
    return { d, own, cv, t, text: '' };
  }).filter(Boolean);

  function paintSigns() {
    for (const s of signs) {
      const held = s.own.filter((c) => c.shown?.holder !== 'open').map((c) => c.shown?.who);
      const who = held.find((w, i) => w && held.indexOf(w) !== i) ?? '';
      const text = `${s.d.name}|${who}`;
      if (text === s.text) continue;
      s.text = text;
      const g = s.cv.getContext('2d');
      const [name, tail] = [s.d.name.toUpperCase(), who && ` · ${who.toUpperCase()}`];
      let px = 60;
      const font = () => { g.font = `800 ${px}px "Libre Franklin", "Helvetica Neue", sans-serif`; };
      font();
      const wide = g.measureText(name + tail).width;
      if (wide > 1000) { px = Math.floor((px * 1000) / wide); font(); }
      g.clearRect(0, 0, 1024, 84);
      g.textBaseline = 'middle';
      const a = g.measureText(name).width;
      const at = 512 - (a + g.measureText(tail).width) / 2;
      g.lineWidth = 9;
      g.lineJoin = 'round';
      g.strokeStyle = 'rgba(40, 36, 30, 0.85)';
      g.strokeText(name + tail, at, 44);
      g.fillStyle = '#f6f1e3';
      g.fillText(name, at, 44);
      g.fillStyle = '#ffd98a';
      g.fillText(tail, at + a, 44);
      s.t.needsUpdate = true;
    }
  }

  /** The look of a corner as it is now, at once. */
  function settle(c) {
    c.shown = { holder: c.holder, who: c.who };
    c.kerb.material.color.copy(colorOf(c));
    c.kerb.material.emissive.copy(c.kerb.material.color);
    c.pad.material.color.copy(c.kerb.material.color).lerp(WHITE, 0.45);
    c.mast.visible = c.holder !== 'open';
    if (c.mast.visible) c.cloth.material = flagOf(c);
    c.wash.visible = false;
    c.turn = null;
  }

  function setCorners(list) {
    let changed = false;
    for (const c of corners) {
      const now = list.find((x) => x.id === c.id);
      if (!now) continue;
      Object.assign(c, now);
      // A corner that changed hands keeps its old colours until the player is looking: see `flip`.
      if (c.shown && c.shown.holder !== c.holder) { c.late ??= performance.now(); continue; }
      c.late = null;
      settle(c);
      changed = true;
    }
    paintSigns();
    return changed;
  }

  const FLIP = 1500;
  /** The corner changes hands before the player's eyes: the flag comes down, the paint spreads, the new one goes up. */
  function flip(id, now) {
    const c = corners.find((x) => x.id === id);
    if (!c?.shown || c.shown.holder === c.holder) return null;
    c.late = null;
    c.turn = { start: now, raised: false };
    c.wash.material.color.copy(colorOf(c));
    return c;
  }

  const mist = flat(1700, 1700, new THREE.MeshBasicMaterial({ map: keep(mistTexture(0.125, 0.215)), transparent: true, depthWrite: false, depthTest: false, fog: false }), 27, 2, 54, 20);
  // Past the last street the city melts into the paper it is printed on.
  flat(3400, 3400, new THREE.MeshBasicMaterial({ map: keep(mistTexture(0.122, 0.172)), transparent: true, depthWrite: false, depthTest: false, fog: false }), 0, 2, 0, 19);
  let lift = null;
  /** Clears the mist for good; `now` plays it. */
  function clearMist(now) {
    if (!mist.visible || lift) return;
    if (now) lift = { start: now };
    else mist.visible = false;
  }

  /** `true` while something is still moving. */
  function update(now, still) {
    let busy = false;
    for (const c of corners) {
      // Nobody came to look at it: the map must not lie for long.
      if (c.late && now - c.late > 30000) { c.late = null; settle(c); paintSigns(); }
      c.cloth.rotation.y = (still ? 0.12 : Math.sin(now / 420 + c.b.c.x) * 0.16);
      if (!c.turn) continue;
      busy = true;
      const t = still ? 1 : (now - c.turn.start) / FLIP;
      c.wash.visible = t > 0.15;
      c.wash.scale.setScalar(Math.max(0.02, Math.min(1, (t - 0.15) / 0.5)));
      if (t < 0.4) c.cloth.position.y = TOP - (TOP - 2.5) * (t / 0.4);
      else {
        if (!c.turn.raised) {
          c.turn.raised = true;
          c.mast.visible = c.holder !== 'open';
          if (c.mast.visible) c.cloth.material = flagOf(c);
        }
        const u = Math.min(1, (t - 0.4) / 0.45);
        c.cloth.position.y = 2.5 + (TOP - 2.5) * (1 - (1 - u) ** 3);
      }
      if (t >= 1) { c.cloth.position.y = TOP; settle(c); paintSigns(); }
    }
    if (lift) {
      busy = true;
      const t = Math.min(1, (now - lift.start) / 1700);
      mist.scale.setScalar(1 + t * 2.2);
      mist.material.opacity = 1 - t * t;
      if (t >= 1 || still) { mist.visible = false; lift = null; }
    }
    return busy;
  }

  function setMode(next) {
    if (mode === next) return;
    mode = next;
    for (const c of corners) if (!c.turn && !c.late) settle(c);
  }

  setCorners(corners.map((c) => ({ ...c })));
  return { setCorners, setMode, flip, clearMist, update };
}
