// The world under the American board: one map. The world sheet lies in the board's own scene and
// projection, America is open, and every other country sits under a drifting fog, marked Coming Soon,
// the way an open-world map stays clouded until a region opens.
//
// Inputs are processed assets served by the app (tools/atlas/build_atlas.py):
//   /atlas/countries.json  Natural Earth outlines with English and French names
//   /atlas/rivers.json     Natural Earth major rivers
//   /atlas/relief.webp     Copernicus DEM GLO-90 elevation, equirectangular. Optional: flat without it.
import * as THREE from 'three';
import { fileAt } from '/js/brick.js';

const PLAYABLE = 'USA';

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

/** A pause between two long steps, so the page answers a tap while the world is being drawn. */
const breathe = () => new Promise((done) => setTimeout(done, 0));

/** A tangent-space normal map from the elevation, so the lamp picks out the mountains. */
function normalsFrom(img, small) {
  const w = small ? img.width / 2 : img.width;
  const h = small ? img.height / 2 : img.height;
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  const g = c.getContext('2d', { willReadFrequently: true });
  g.drawImage(img, 0, 0, w, h);
  const read = g.getImageData(0, 0, w, h);
  const src = new Uint32Array(read.data.buffer);
  const out = new Uint32Array(w * h);
  // Half the pixels means twice the slope from one to the next.
  const k = (small ? 1.1 : 2.2) / 255;
  for (let y = 0; y < h; y++) {
    // East meets west, but the North Pole does not touch Antarctica.
    const row = y * w;
    const up = Math.max(0, y - 1) * w;
    const down = Math.min(h - 1, y + 1) * w;
    for (let x = 0; x < w; x++) {
      const dx = ((src[row + (x + 1 === w ? 0 : x + 1)] & 255) - (src[row + (x ? x - 1 : w - 1)] & 255)) * k;
      const dy = ((src[down + x] & 255) - (src[up + x] & 255)) * k;
      if (!dx && !dy) { out[row + x] = 0xffff7f7f; continue; }
      const len = 127.5 / Math.sqrt(dx * dx + dy * dy + 1);
      out[row + x] = (255 << 24) | ((len + 127.5) << 16) | ((dy * len + 127.5) << 8) | (127.5 - dx * len);
    }
  }
  g.putImageData(new ImageData(new Uint8ClampedArray(out.buffer), w, h), 0, 0);
  return new THREE.CanvasTexture(c);
}

/** Closed land: paper with a fine engraver's hatching, light enough to stay quiet up close. */
function hatch(g) {
  const p = document.createElement('canvas');
  p.width = p.height = 128;
  const pg = p.getContext('2d');
  pg.fillStyle = '#948c7a';
  pg.fillRect(0, 0, 128, 128);
  pg.strokeStyle = 'rgba(30, 26, 20, 0.1)';
  pg.lineWidth = 0.8;
  pg.beginPath();
  for (let i = -128; i < 128; i += 4) { pg.moveTo(i, 128); pg.lineTo(i + 128, 0); }
  pg.stroke();
  return g.createPattern(p, 'repeat');
}

/** Paper grain, laid once over the whole sheet: baked in, so it costs nothing to draw. */
function grain(g, W, H) {
  const N = 256;
  const p = document.createElement('canvas');
  p.width = p.height = N;
  const pg = p.getContext('2d');
  const img = pg.createImageData(N, N);
  for (let i = 0; i < N * N; i++) {
    const v = Math.random();
    img.data.set(v < 0.5 ? [20, 16, 10, (0.5 - v) * 44] : [255, 246, 226, (v - 0.5) * 30], i * 4);
  }
  pg.putImageData(img, 0, 0);
  g.fillStyle = g.createPattern(p, 'repeat');
  g.fillRect(0, 0, W, H);
}

/** A soft, tiling cloud texture: a few octaves of smoothed noise. */
function cloudTexture() {
  const N = 256;
  const out = document.createElement('canvas');
  out.width = out.height = N;
  const g = out.getContext('2d');
  g.fillStyle = '#808080';
  g.fillRect(0, 0, N, N);
  for (const [cells, alpha] of [[4, 0.55], [8, 0.4], [16, 0.3], [32, 0.2]]) {
    const small = document.createElement('canvas');
    small.width = small.height = cells;
    const sg = small.getContext('2d');
    const img = sg.createImageData(cells, cells);
    for (let i = 0; i < cells * cells; i++) {
      const v = Math.floor(Math.random() * 256);
      img.data.set([v, v, v, 255], i * 4);
    }
    sg.putImageData(img, 0, 0);
    // Tile 3x3 before scaling so the smoothing wraps and the texture repeats without seams.
    const tiled = document.createElement('canvas');
    tiled.width = tiled.height = cells * 3;
    const tg = tiled.getContext('2d');
    for (let y = 0; y < 3; y++) for (let x = 0; x < 3; x++) tg.drawImage(small, x * cells, y * cells);
    g.globalAlpha = alpha;
    g.imageSmoothingEnabled = true;
    g.imageSmoothingQuality = 'high';
    g.drawImage(tiled, cells, cells, cells, cells, 0, 0, N, N);
  }
  g.globalAlpha = 1;
  const t = new THREE.CanvasTexture(out);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  return t;
}

const FOG_VERTEX = `
varying vec2 vUv;
void main() {
  vUv = uv;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;

const FOG_FRAGMENT = `
uniform sampler2D uMask;
uniform sampler2D uNoise;
uniform sampler2D uLand;
uniform float uTime;
uniform vec2 uScale;
uniform vec2 uSpan;
varying vec2 vUv;

float fbm(vec2 p) {
  float s = texture2D(uNoise, p).r * 0.66;
  s += texture2D(uNoise, p * 2.03 + vec2(0.37, 0.71)).r * 0.26;
  s += texture2D(uNoise, p * 4.07 + vec2(0.13, 0.29)).r * 0.08;
  return s;
}

void main() {
  // The fog plane reaches past the world sheet; w is the position on the sheet itself.
  vec2 w = (vUv - 0.5) * uSpan + 0.5;
  bool inside = w.x >= 0.0 && w.x <= 1.0 && w.y >= 0.0 && w.y <= 1.0;
  float m = inside ? texture2D(uMask, w).a : 1.0;
  if (m < 0.004) discard;
  vec2 p = w * uScale;
  vec2 drift = vec2(uTime * 0.0035, uTime * 0.0012);
  // Warp the clouds by a slower field: billows instead of speckle.
  vec2 q = vec2(texture2D(uNoise, p * 0.5 + drift * 0.6).r, texture2D(uNoise, p * 0.5 + vec2(0.52, 0.13) - drift * 0.4).r);
  vec2 at = p + (q - 0.5) * 0.1 + drift;
  float n = fbm(at);
  // A wall of cloud where the open land ends, as on a map still being uncovered.
  float rim = smoothstep(0.0, 0.5, m) * smoothstep(1.0, 0.55, m);
  float dens = smoothstep(0.37, 0.66, n + rim * 0.25);
  // Light from the north-west: tops bright, the side away from it in soft shadow.
  float behind = texture2D(uNoise, at + vec2(0.035, -0.025)).r * 0.6 + n * 0.4;
  float shade = clamp(0.6 + (n - behind) * 3.5, 0.0, 1.0);
  vec3 shadow = vec3(0.45, 0.47, 0.48);
  vec3 lit = vec3(0.97, 0.94, 0.88);
  vec3 col = mix(shadow, lit, mix(0.35, 1.0, shade) * mix(0.55, 1.0, dens));
  float land = inside ? texture2D(uLand, w).r : 0.0;
  col = mix(col, col * vec3(0.8, 0.77, 0.72), land * (1.0 - dens * 0.75));
  gl_FragColor = vec4(col, m * mix(0.3, 0.94, dens));
  #include <colorspace_fragment>
}`;

/**
 * opts: {lang: 'en'|'fr', small: bool, proj: {lon0, lat0, k, kx}}: the board's projection, so the
 * world lines up with America. Returns {group, mesh, fog, countries, names, pick(uv), select(id),
 * centre(id), name(c), setLang(lang), tick(seconds), dispose}.
 */
/**
 * Paints with soft edges. Safari has no canvas blur: there the paint goes on a small canvas that is
 * stretched back in doubling steps, which blurs it just as well.
 */
function softly(g, px, paint) {
  if ('filter' in g) {
    g.filter = `blur(${px}px)`;
    paint(g);
    g.filter = 'none';
    return;
  }
  const { width: w, height: h } = g.canvas;
  let k = Math.max(1, px * 1.5);
  const sheet = (scale) => {
    const c = document.createElement('canvas');
    c.width = Math.ceil(w / scale);
    c.height = Math.ceil(h / scale);
    return c;
  };
  let c = sheet(k);
  const s = c.getContext('2d');
  s.scale(c.width / w, c.height / h);
  paint(s);
  while (k > 2) {
    k /= 2;
    const up = sheet(k);
    const u = up.getContext('2d');
    u.imageSmoothingQuality = 'high';
    u.drawImage(c, 0, 0, up.width, up.height);
    c = up;
  }
  g.drawImage(c, 0, 0, w, h);
}

export async function buildAtlas(opts) {
  const { lon0, lat0, k, kx } = opts.proj;
  const lonX = (lon) => (lon - lon0) * kx;
  const latZ = (lat) => -(lat - lat0) * k;
  const json = (url) => fetch(url).then((r) => (r.ok ? r.json() : [])).catch(() => []);
  const [countries, rivers, relief] = await Promise.all([
    json(fileAt('/atlas/countries.json')),
    json(fileAt('/atlas/rivers.json')),
    loadImage(fileAt('/atlas/relief.webp')),
  ]);
  let lang = opts.lang;

  // The colour sheet: slate sea, land under the fog, America dark under the board.
  const W = opts.small ? 2048 : 4096;
  const H = W / 2;
  const canvas = document.createElement('canvas');
  canvas.width = W; canvas.height = H;
  const g = canvas.getContext('2d');
  const land = hatch(g);
  const px = (lon) => ((lon + 180) / 360) * W;
  const py = (lat) => ((90 - lat) / 180) * H;
  const pathOf = (c, sx, sy) => {
    const p = new Path2D();
    for (const rings of c.polys) {
      for (const r of rings) {
        p.moveTo(sx(r[0]), sy(r[1]));
        for (let i = 2; i < r.length; i += 2) p.lineTo(sx(r[i]), sy(r[i + 1]));
        p.closePath();
      }
    }
    return p;
  };
  const paths = new Map(countries.map((c) => [c.id, pathOf(c, px, py)]));
  const line = W / 2048;
  const coasts = new Path2D();
  for (const p of paths.values()) coasts.addPath(p);
  function drawRivers() {
    g.strokeStyle = 'rgba(52, 86, 104, 0.7)';
    g.lineCap = 'round';
    g.lineJoin = 'round';
    for (const r of rivers) {
      g.lineWidth = (r.rank <= 2 ? 1.6 : r.rank <= 4 ? 1.1 : 0.8) * line;
      g.beginPath();
      g.moveTo(px(r.pts[0]), py(r.pts[1]));
      for (let i = 2; i < r.pts.length; i += 2) g.lineTo(px(r.pts[i]), py(r.pts[i + 1]));
      g.stroke();
    }
  }
  /** The whole sheet, drawn once. */
  function paint() {
    g.fillStyle = '#34505c';
    g.fillRect(0, 0, W, H);
    g.strokeStyle = 'rgba(220, 230, 230, 0.1)';
    g.lineWidth = line;
    for (let lon = -180; lon <= 180; lon += 15) { g.beginPath(); g.moveTo(px(lon), 0); g.lineTo(px(lon), H); g.stroke(); }
    for (let lat = -75; lat <= 75; lat += 15) { g.beginPath(); g.moveTo(0, py(lat)); g.lineTo(W, py(lat)); g.stroke(); }
    // Waterlines: the sea pales in bands towards every coast, as on an engraved chart.
    g.lineJoin = 'round';
    g.strokeStyle = 'rgba(196, 214, 210, 0.13)';
    for (const w of [15, 9.5, 5]) {
      g.lineWidth = w * line;
      g.stroke(coasts);
    }
    for (const c of countries) {
      const p = paths.get(c.id);
      // America lies under the board: what shows between its states is water, the Great Lakes.
      g.fillStyle = c.id === PLAYABLE ? '#3b5a66' : land;
      g.fill(p, 'evenodd');
      g.strokeStyle = 'rgba(30, 27, 22, 0.6)';
      g.lineWidth = 0.8 * line;
      g.stroke(p);
    }
    drawRivers();
    grain(g, W, H);
  }
  // Selecting a country paints it alone and keeps what was under it, to put back afterwards.
  let under = null;
  function select(id) {
    if (under) g.drawImage(under.patch, under.x, under.y);
    under = null;
    const c = id && id !== PLAYABLE && countries.find((o) => o.id === id);
    if (c) {
      let [x0, y0, x1, y1] = [W, H, 0, 0];
      for (const rings of c.polys) {
        const o = rings[0];
        for (let i = 0; i < o.length; i += 2) {
          x0 = Math.min(x0, px(o[i])); x1 = Math.max(x1, px(o[i]));
          y0 = Math.min(y0, py(o[i + 1])); y1 = Math.max(y1, py(o[i + 1]));
        }
      }
      const pad = 4 * line;
      const x = Math.max(0, Math.floor(x0 - pad));
      const y = Math.max(0, Math.floor(y0 - pad));
      const patch = document.createElement('canvas');
      patch.width = Math.min(W, Math.ceil(x1 + pad)) - x;
      patch.height = Math.min(H, Math.ceil(y1 + pad)) - y;
      patch.getContext('2d').drawImage(canvas, -x, -y);
      under = { patch, x, y };
      const p = paths.get(c.id);
      g.fillStyle = '#b3ab98';
      g.fill(p, 'evenodd');
      g.save();
      g.clip(p, 'evenodd');
      drawRivers();
      g.restore();
      g.strokeStyle = '#121110';
      g.lineWidth = 2.4 * line;
      g.stroke(p);
    }
    tex.needsUpdate = true;
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 4;
  await breathe();
  paint();
  await breathe();

  const SW = 360 * kx;
  const SH = 180 * k;
  const geo = new THREE.PlaneGeometry(SW, SH);
  geo.rotateX(-Math.PI / 2);
  geo.translate(lonX(0), 0, latZ(0));
  // Lambert: the same lamp and relief as a standard material, at a fraction of the cost.
  const mat = new THREE.MeshLambertMaterial({ map: tex });
  let normalTex = null;
  if (relief) {
    await breathe();
    normalTex = normalsFrom(relief, opts.small);
    await breathe();
    mat.normalMap = normalTex;
    mat.normalScale.set(2.2, 2.2);
  }
  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.y = -0.6;
  // The lamp's shadows fall on America only; sampling them across the whole world cost frames.

  // Past the poles and the date line, more fogged sea: the map never ends in a void.
  const apronGeo = new THREE.PlaneGeometry(SW * 3, SH * 4);
  apronGeo.rotateX(-Math.PI / 2);
  apronGeo.translate(lonX(0), 0, latZ(0));
  // Drawn first and leaving no depth, so it never flickers against the sheet.
  const apronMat = new THREE.MeshLambertMaterial({ color: 0x34505c, depthWrite: false });
  const apron = new THREE.Mesh(apronGeo, apronMat);
  apron.renderOrder = -1;
  apron.position.y = -1.2;

  // The fog: thick over every country but America, thinner over the seas along its coasts.
  const F = opts.small ? 1024 : 2048;
  const maskCanvas = document.createElement('canvas');
  maskCanvas.width = F; maskCanvas.height = F / 2;
  const mg = maskCanvas.getContext('2d');
  mg.fillStyle = '#fff';
  mg.fillRect(0, 0, F, F / 2);
  const us = countries.find((c) => c.id === PLAYABLE);
  if (us) {
    const fx = (lon) => ((lon + 180) / 360) * F;
    const fy = (lat) => ((90 - lat) / 180) * (F / 2);
    const usPath = pathOf(us, fx, fy);
    mg.globalCompositeOperation = 'destination-out';
    mg.globalAlpha = 0.55;
    softly(mg, F / 90, (g) => { g.lineWidth = F / 70; g.stroke(usPath); });
    softly(mg, F / 90, (g) => g.fill(usPath, 'evenodd'));
    mg.globalAlpha = 1;
    softly(mg, F / 600, (g) => g.fill(usPath, 'evenodd'));
    // The Aleutians reach the edge of the sheet: close the fog again before it, or the edge shows as a cut.
    mg.globalCompositeOperation = 'source-over';
    for (const [edge, inner] of [[0, F * 0.045], [F, F * 0.955]]) {
      const fade = mg.createLinearGradient(edge, 0, inner, 0);
      fade.addColorStop(0, 'rgba(255, 255, 255, 1)');
      fade.addColorStop(0.15, 'rgba(255, 255, 255, 1)');
      fade.addColorStop(1, 'rgba(255, 255, 255, 0)');
      mg.fillStyle = fade;
      mg.fillRect(Math.min(edge, inner), 0, F * 0.045, F / 2);
    }
  }
  const mask = new THREE.CanvasTexture(maskCanvas);
  await breathe();
  // Land in white on black, softened: lets the fog shade the continents it hides.
  const landCanvas = document.createElement('canvas');
  landCanvas.width = F; landCanvas.height = F / 2;
  const lg = landCanvas.getContext('2d');
  lg.fillStyle = '#000';
  lg.fillRect(0, 0, F, F / 2);
  lg.fillStyle = '#fff';
  {
    const fx = (lon) => ((lon + 180) / 360) * F;
    const fy = (lat) => ((90 - lat) / 180) * (F / 2);
    softly(lg, F / 1400, (g) => { g.fillStyle = '#fff'; for (const c of countries) g.fill(pathOf(c, fx, fy), 'evenodd'); });
  }
  const landTex = new THREE.CanvasTexture(landCanvas);
  const noise = cloudTexture();
  const fogUniforms = {
    uMask: { value: mask },
    uNoise: { value: noise },
    uLand: { value: landTex },
    uTime: { value: 0 },
    uScale: { value: new THREE.Vector2(2.2, 1.1) },
    uSpan: { value: new THREE.Vector2(3, 4) },
  };
  const fogMat = new THREE.ShaderMaterial({
    uniforms: fogUniforms,
    vertexShader: FOG_VERTEX,
    fragmentShader: FOG_FRAGMENT,
    transparent: true,
    depthWrite: false,
  });
  const fog = new THREE.Mesh(apronGeo, fogMat);
  fog.position.y = 7;
  fog.renderOrder = 4;

  const group = new THREE.Group();
  group.add(apron, mesh, fog);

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
      pos: new THREE.Vector3(lonX((w + e) / 2), 9, latZ((s + n) / 2)),
      size: Math.max(lonX(e) - lonX(w), latZ(s) - latZ(n)),
    };
  }

  function name(c) {
    return (lang === 'fr' ? c.fr : c.en) ?? c.id;
  }

  // Names over the fog, revealed as the camera comes closer: the most important first, then the biggest.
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
      country: c,
      text: name(c),
      rank: c.rank,
      size: area(c),
      pos: new THREE.Vector3(lonX(c.label[0]), 9, latZ(c.label[1])),
    }))
    .sort((a, b) => a.rank - b.rank || b.size - a.size);

  function setLang(l) {
    lang = l;
    for (const n of names) n.text = name(n.country);
  }

  function tick(seconds) {
    fogUniforms.uTime.value = seconds;
  }

  function dispose() {
    geo.dispose();
    mat.dispose();
    apronGeo.dispose();
    apronMat.dispose();
    tex.dispose();
    normalTex?.dispose();
    fogMat.dispose();
    mask.dispose();
    noise.dispose();
    landTex.dispose();
  }

  return { group, mesh, fog, countries, names, pick, select, centre, name, setLang, tick, dispose, hasRelief: !!relief };
}
