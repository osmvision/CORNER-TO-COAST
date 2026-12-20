// The world atlas: a flat world sheet with raised relief, lying on the table under a lamp.
// Only the United States can be played; every other country sits under fog, marked Coming Soon.
//
// Inputs are processed assets served by the app (tools/atlas/build_atlas.py):
//   /atlas/countries.json  Natural Earth outlines with English and French names
//   /atlas/rivers.json     Natural Earth major rivers
//   /atlas/relief.png      Copernicus DEM GLO-90 elevation, equirectangular. Optional: flat without it.
import * as THREE from 'three';

const SHEET_W = 2000;
const SHEET_H = 1000;
const PLAYABLE = 'USA';
const RELIEF = 26;

const lonX = (lon) => (lon / 360) * SHEET_W;
const latZ = (lat) => (-lat / 180) * SHEET_H;

function inRing(ring, lon, lat) {
  let inside = false;
  for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
    const xi = ring[i], yi = ring[i + 1], xj = ring[j], yj = ring[j + 1];
    if ((yi > lat) !== (yj > lat) && lon < ((xj - xi) * (lat - yi)) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}

function contains(country, lon, lat) {
  const [w, s, e, n] = country.box;
  if (lon < w || lon > e || lat < s || lat > n) return false;
  return country.polys.some((rings) => inRing(rings[0], lon, lat) && !rings.slice(1).some((h) => inRing(h, lon, lat)));
}

function loadImage(src) {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    img.src = src;
  });
}

/** A tangent-space normal map from the elevation, so the lamp picks out the mountains. */
function normalsFrom(img) {
  const w = img.width, h = img.height;
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  const g = c.getContext('2d', { willReadFrequently: true });
  g.drawImage(img, 0, 0);
  const src = g.getImageData(0, 0, w, h).data;
  const out = g.createImageData(w, h);
  const at = (x, y) => src[(((y + h) % h) * w + ((x + w) % w)) * 4];
  const k = 2.2;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const dx = (at(x + 1, y) - at(x - 1, y)) * k / 255;
      const dy = (at(x, y + 1) - at(x, y - 1)) * k / 255;
      const len = Math.hypot(dx, dy, 1);
      const i = (y * w + x) * 4;
      out.data[i] = (-dx / len * 0.5 + 0.5) * 255;
      out.data[i + 1] = (dy / len * 0.5 + 0.5) * 255;
      out.data[i + 2] = (1 / len * 0.5 + 0.5) * 255;
      out.data[i + 3] = 255;
    }
  }
  g.putImageData(out, 0, 0);
  return new THREE.CanvasTexture(c);
}

function hatch(g) {
  const p = document.createElement('canvas');
  p.width = p.height = 8;
  const pg = p.getContext('2d');
  pg.fillStyle = '#8f897b';
  pg.fillRect(0, 0, 8, 8);
  pg.strokeStyle = 'rgba(30, 26, 20, 0.18)';
  pg.lineWidth = 1;
  pg.beginPath(); pg.moveTo(0, 8); pg.lineTo(8, 0); pg.stroke();
  return g.createPattern(p, 'repeat');
}

/**
 * opts: {lang: 'en'|'fr', small: bool}
 * Returns {scene, mesh, countries, pick(uv), select(id), centre(id), dispose}.
 */
export async function buildAtlas(opts) {
  const json = (url) => fetch(url).then((r) => (r.ok ? r.json() : [])).catch(() => []);
  const [countries, rivers, relief] = await Promise.all([
    json('/atlas/countries.json'),
    json('/atlas/rivers.json'),
    loadImage('/atlas/relief.png'),
  ]);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(0x0b0907);
  scene.fog = new THREE.Fog(0x0b0907, 4200, 9000);

  // The colour sheet: pale sea, fogged countries, America in clean paper.
  const W = opts.small ? 2048 : 4096;
  const H = W / 2;
  const canvas = document.createElement('canvas');
  canvas.width = W; canvas.height = H;
  const g = canvas.getContext('2d');
  const fog = hatch(g);
  const px = (lon) => ((lon + 180) / 360) * W;
  const py = (lat) => ((90 - lat) / 180) * H;
  const paths = new Map(countries.map((c) => {
    const p = new Path2D();
    for (const rings of c.polys) {
      for (const r of rings) {
        p.moveTo(px(r[0]), py(r[1]));
        for (let i = 2; i < r.length; i += 2) p.lineTo(px(r[i]), py(r[i + 1]));
        p.closePath();
      }
    }
    return [c.id, p];
  }));
  const line = W / 2048;
  function paint(selected) {
    g.fillStyle = '#cfd5cb';
    g.fillRect(0, 0, W, H);
    g.strokeStyle = 'rgba(40, 60, 70, 0.12)';
    g.lineWidth = line;
    for (let lon = -180; lon <= 180; lon += 15) { g.beginPath(); g.moveTo(px(lon), 0); g.lineTo(px(lon), H); g.stroke(); }
    for (let lat = -75; lat <= 75; lat += 15) { g.beginPath(); g.moveTo(0, py(lat)); g.lineTo(W, py(lat)); g.stroke(); }
    for (const c of countries) {
      if (c.id === PLAYABLE) continue;
      const p = paths.get(c.id);
      g.fillStyle = c.id === selected ? '#a49d8c' : fog;
      g.fill(p, 'evenodd');
      g.strokeStyle = c.id === selected ? '#121110' : 'rgba(40, 36, 30, 0.55)';
      g.lineWidth = (c.id === selected ? 2.4 : 0.8) * line;
      g.stroke(p);
    }
    const us = paths.get(PLAYABLE);
    if (us) {
      g.fillStyle = '#f6efda';
      g.fill(us, 'evenodd');
    }
    // Rivers orient the eye; thin and quiet so borders stay the stronger line.
    g.strokeStyle = 'rgba(52, 86, 104, 0.6)';
    g.lineCap = 'round';
    g.lineJoin = 'round';
    for (const r of rivers) {
      g.lineWidth = (r.rank <= 2 ? 1.6 : r.rank <= 4 ? 1.1 : 0.8) * line;
      g.beginPath();
      g.moveTo(px(r.pts[0]), py(r.pts[1]));
      for (let i = 2; i < r.pts.length; i += 2) g.lineTo(px(r.pts[i]), py(r.pts[i + 1]));
      g.stroke();
    }
    if (us) {
      g.strokeStyle = '#c8201a';
      g.lineWidth = 3 * line;
      g.stroke(us);
    }
    tex.needsUpdate = true;
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 8;
  paint(null);

  const seg = opts.small ? [256, 128] : [512, 256];
  const geo = new THREE.PlaneGeometry(SHEET_W, SHEET_H, seg[0], seg[1]);
  geo.rotateX(-Math.PI / 2);
  const mat = new THREE.MeshStandardMaterial({ map: tex, roughness: 0.92 });
  let heightTex = null;
  let normalTex = null;
  if (relief) {
    heightTex = new THREE.Texture(relief);
    heightTex.needsUpdate = true;
    normalTex = normalsFrom(relief);
    Object.assign(mat, { displacementMap: heightTex, displacementScale: RELIEF, normalMap: normalTex });
    mat.normalScale.set(1.6, 1.6);
  }
  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.y = 3;
  mesh.receiveShadow = true;
  scene.add(mesh);

  // The sheet's edge and the felt under it.
  const backing = new THREE.Mesh(
    new THREE.BoxGeometry(SHEET_W + 24, 4, SHEET_H + 24),
    new THREE.MeshStandardMaterial({ color: 0x2a2520, roughness: 0.8 }),
  );
  backing.position.y = 0;
  scene.add(backing);
  const felt = new THREE.Mesh(
    new THREE.PlaneGeometry(8000, 8000),
    new THREE.MeshStandardMaterial({ color: 0x1d4a32, roughness: 1 }),
  );
  felt.rotation.x = -Math.PI / 2;
  felt.position.y = -2;
  scene.add(felt);

  scene.add(new THREE.HemisphereLight(0xffe8c8, 0x140f0a, 0.7));
  const lamp = new THREE.DirectionalLight(0xffe2b8, 2.4);
  lamp.position.set(-700, 900, -500);
  scene.add(lamp);

  function pick(uv) {
    const lon = uv.x * 360 - 180;
    const lat = uv.y * 180 - 90;
    return countries.find((c) => contains(c, lon, lat)) ?? null;
  }

  function centre(id) {
    const c = countries.find((x) => x.id === id);
    if (!c) return null;
    // The biggest polygon's box: keeps Alaska and overseas islands out of the middle.
    let best = null;
    let area = -1;
    for (const rings of c.polys) {
      const r = rings[0];
      let w = 180, s = 90, e = -180, n = -90;
      for (let i = 0; i < r.length; i += 2) {
        w = Math.min(w, r[i]); e = Math.max(e, r[i]); s = Math.min(s, r[i + 1]); n = Math.max(n, r[i + 1]);
      }
      const a = (e - w) * (n - s);
      if (a > area) { area = a; best = [w, s, e, n]; }
    }
    const [w, s, e, n] = best;
    return {
      pos: new THREE.Vector3(lonX((w + e) / 2), 3 + RELIEF * 0.4, latZ((s + n) / 2)),
      size: Math.max(lonX(e) - lonX(w), latZ(s) - latZ(n)),
    };
  }

  function name(c) {
    return (opts.lang === 'fr' ? c.fr : c.en) ?? c.id;
  }

  function dispose() {
    geo.dispose();
    mat.dispose();
    tex.dispose();
    heightTex?.dispose();
    normalTex?.dispose();
    backing.geometry.dispose();
    backing.material.dispose();
    felt.geometry.dispose();
    felt.material.dispose();
  }

  // Names to show as the camera comes closer: the most important first, then the biggest.
  const area = (c) => {
    let a = 0;
    for (const rings of c.polys) {
      const r = rings[0];
      for (let i = 0; i + 3 < r.length; i += 2) a += r[i] * r[i + 3] - r[i + 2] * r[i + 1];
    }
    return Math.abs(a / 2);
  };
  const names = countries
    .filter((c) => c.id !== PLAYABLE && c.label && c.rank <= 5)
    .map((c) => ({
      id: c.id,
      text: name(c),
      rank: c.rank,
      size: area(c),
      pos: new THREE.Vector3(lonX(c.label[0]), 3 + RELIEF * 0.5, latZ(c.label[1])),
    }))
    .sort((a, b) => a.rank - b.rank || b.size - a.size);

  return { scene, mesh, countries, names, pick, select: paint, centre, name, dispose, hasRelief: !!relief };
}
