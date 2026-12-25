// The player's own streets, as the home view draws them: nine corners in three rows, each with a
// building of its own on ground the colour of whoever holds it, the name of the street painted on
// the asphalt, and the rest of the city in the mist until the player has a name there.
import * as THREE from 'three';
import { building } from '/js/skyline.js';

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

const WARM = 0xffcf7a;
const CREAM = 0xf1e6cf;

/** What stands on a corner, at the back of its block: the front is left to its name. */
export function cornerBuilding(kit, id, x, z) {
  z -= 6;
  const y = 1.6;
  const box = (w, h, d, c, dx, dy, dz, lit) => kit.box(w, h, d, c, x + dx, y + dy, z + dz, lit);
  const post = (r1, r2, h, c, dx, dy, dz, lit, n) => kit.post(r1, r2, h, c, x + dx, y + dy, z + dz, lit, n);
  const make = {
    // Three brownstones and the steps where the dice roll.
    stoop() {
      [[-12, 0x8a4a38, 19], [0, 0xa2583f, 22], [12, 0x7a4434, 18]].forEach(([dx, c, h]) => {
        box(11.4, h, 16, c, dx, 0, 0);
        box(12.4, 1.4, 17.4, 0x4a2a22, dx, h, 0);
        for (const dy of [6, 12]) for (const a of [-2.8, 2.8]) box(2.6, 3.6, 0.5, WARM, dx + a, dy, 8.2, true);
        box(3, 5, 0.6, 0x2b1c18, dx, 0, 8.3);
      });
      for (let i = 0; i < 4; i++) box(8, 1.1, 2, 0xcdbfa4, 0, 3.3 - i * 1.1, 9.4 + i * 1.8);
      for (const dx of [-4.6, 4.6]) box(0.7, 4.6, 7.4, 0x3a2620, dx, 0, 12);
    },
    kim() {
      box(30, 12, 18, 0xe3d6b6, 0, 0, 0);
      box(31.5, 1.4, 19.5, 0x3f7d53, 0, 12, 0);
      box(26, 5, 0.6, WARM, 0, 1.6, 9.2, true);
      box(18, 3.6, 0.8, 0x2f7a4a, 0, 13.4, 8, true);
      for (let i = 0; i < 8; i++) box(3.6, 0.7, 5, i % 2 ? 0xfaf5e8 : 0x3f9a5c, -12.6 + i * 3.6, 7.6, 11.4);
      [0xe0261d, 0xe8b330, 0x6fae3f, 0xe07a2a, 0x9c4f8f].forEach((c, i) => box(4, 2.2, 3, c, -11 + i * 5.5, 0, 13));
    },
    // A bus at its shelter, and the pay phone.
    shelter() {
      box(34, 0.5, 12, 0xa39b88, 0, 0, 8);
      box(9.5, 8, 26, 0x2f6fa3, -9, 1, -2, false);
      box(9.7, 2.6, 24, 0xe8f3f8, -9, 5, -2, true);
      box(7, 1.6, 0.6, WARM, -9, 7.2, 11.2, true);
      for (const dx of [2, 15]) for (const dz of [1, 8]) post(0.4, 0.4, 9, 0x4d5358, dx, 0, dz);
      box(15.5, 0.9, 9, 0x4d5358, 8.5, 9, 4.5);
      box(13, 7, 0.4, 0xcfe6ea, 8.5, 1, 1);
      box(0.8, 6.4, 5, 0xffe9a8, 15.2, 1, 4.5, true);
      box(9, 1, 2.6, 0x8a5a36, 8, 2, 4);
      box(3.4, 8.4, 3.4, 0x2a6f9c, 16, 0, 14);
      box(3.6, 1.4, 3.6, WARM, 16, 8.4, 14, true);
    },
    goldstar() {
      building(kit, 'pawn', x, z, y);
    },
    // The marquee, its bulbs, and the sign one letter wide.
    rialto() {
      box(30, 18, 20, 0x7a2430, 0, 0, -1);
      box(31, 1.6, 21, 0xe8b330, 0, 18, -1);
      box(26, 5, 7, 0xb01f2b, 0, 8, 11.5);
      box(24, 3.4, 0.6, 0xfff6d8, 0, 8.8, 15.2, true);
      for (let i = 0; i < 9; i++) box(1.1, 1.1, 0.8, 0xffd27a, -12 + i * 3, 13.2, 15, true);
      box(4.4, 19, 2.4, 0xe0261d, 0, 14, 9.6);
      for (let i = 0; i < 5; i++) box(2.6, 2.2, 0.6, 0xfff2c8, 0, 16 + i * 3.4, 11, true);
      for (const dx of [-5, 5]) box(6, 6, 0.6, WARM, dx, 0, 9.4, true);
    },
    cabstand() {
      box(13, 9, 9, 0x4d5358, -9, 0, -6);
      box(14, 1.2, 10, 0xe8b330, -9, 9, -6);
      box(9, 3.6, 0.6, WARM, -9, 3, -1.2, true);
      for (let i = 0; i < 6; i++) {
        const [dx, dz] = [-13 + (i % 3) * 13, i < 3 ? 13 : 3 - (i % 2)];
        if (i === 3) continue;
        box(6, 2.6, 9.4, 0xf0b41e, dx, 0.4, dz);
        box(5, 1.8, 4.6, 0x2b2b2e, dx, 3, dz);
        box(2.4, 1, 1.2, 0xfff6d8, dx, 4.8, dz, true);
        box(6.2, 0.6, 9.5, 0x23211e, dx, 1.4, dz);
      }
    },
    dock9() {
      building(kit, 'docks', x - 3, z - 2, y);
    },
    barber() {
      box(26, 11, 17, 0x3d6a86, 0, 0, 0);
      box(27.5, 1.3, 18.5, 0xf4efe2, 0, 11, 0);
      box(17, 5, 0.6, WARM, -2.6, 1.6, 8.8, true);
      box(5, 7, 0.6, 0xf4efe2, 9.4, 0, 8.8);
      for (let i = 0; i < 6; i++) post(1.7, 1.7, 2, [0xe0261d, 0xffffff, 0x2a5fbf][i % 3], 16, 2 + i * 2, 9.6, true, 10);
      post(2.2, 1.4, 1.6, 0xe8b330, 16, 14, 9.6);
      box(15, 3, 0.7, 0xe0261d, -2, 12.4, 7.4, true);
    },
    // The interchange on its columns, two cars on it, the fire and the tents below.
    overpass() {
      for (const dx of [-14, 0, 14]) for (const dz of [-8, 0]) box(3, 13, 3, 0x9b9484, dx, 0, dz);
      box(47, 2, 14, 0x77726a, 0, 13, -4);
      for (const dz of [-11, 3]) box(47, 1.8, 0.8, 0xcfc6b2, 0, 15, dz);
      for (let i = 0; i < 6; i++) box(4, 0.2, 0.7, 0xe8b330, -19 + i * 7.6, 15, -4);
      box(8.6, 2.6, 4.8, 0xb03a2e, -9, 15.1, -7.4);
      box(8.6, 2.6, 4.8, 0x2f6f8f, 11, 15.1, -0.6);
      for (const [dx, c] of [[-13, 0x4f7a5a], [12, 0xb07a3a]]) kit.add(new THREE.ConeGeometry(5.4, 7, 4).rotateY(Math.PI / 4), c, x + dx, y + 3.5, z + 10);
      post(1.7, 1.7, 3, 0x4a3b32, 0, 0, 9);
      post(1.5, 0.2, 3.6, 0xff8a2a, 0, 3, 9, true, 6);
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

/** Mist over the city with a hole over the streets; its edge is torn like a bank of fog. */
function mistTexture() {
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
      const a = THREE.MathUtils.smoothstep(far, 0.125, 0.215);
      const i = (y * 256 + x) * 4;
      img.data[i] = tone.r * 255; img.data[i + 1] = tone.g * 255; img.data[i + 2] = tone.b * 255;
      img.data[i + 3] = a * 246;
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
  const ground = keep(new THREE.BoxGeometry(block + 1, 1.7, block + 1));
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
    c.pad = new THREE.Mesh(ground, keep(new THREE.MeshLambertMaterial({ emissive: 0xffffff, emissiveIntensity: 0.18 })));
    c.pad.position.set(x, 0.85, z);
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
    const z = Math.max(...own.map((c) => c.b.c.z)) + block / 2 + street / 2;
    flat(168, 13.8, new THREE.MeshBasicMaterial({ map: keep(t), transparent: true, depthWrite: false, depthTest: false }), x, 0.4, z, 3);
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
    c.pad.material.color.copy(colorOf(c));
    c.pad.material.emissive.copy(c.pad.material.color);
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

  const mist = flat(1700, 1700, new THREE.MeshBasicMaterial({ map: keep(mistTexture()), transparent: true, depthWrite: false, depthTest: false, fog: false }), 27, 2, 54, 20);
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
