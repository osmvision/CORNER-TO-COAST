// The world under the American board: one map. The world sheet lies in the board's own scene and
// projection, America is open, and every other country sits under a drifting fog, marked Coming Soon,
// the way an open-world map stays clouded until a region opens.
//
// Inputs are processed assets served by the app (tools/atlas/build_atlas.py):
//   /atlas/countries.json  Natural Earth outlines with English and French names
//   /atlas/rivers.json     Natural Earth major rivers
//   /atlas/relief.png      Copernicus DEM GLO-90 elevation, equirectangular. Optional: flat without it.
import * as THREE from 'three';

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
varying vec2 vUv;
void main() {
  float m = texture2D(uMask, vUv).a;
  if (m < 0.004) discard;
  vec2 p = vUv * uScale;
  float n1 = texture2D(uNoise, p + vec2(uTime * 0.004, uTime * 0.0015)).r;
  float n2 = texture2D(uNoise, p * 2.3 + vec2(-uTime * 0.007, uTime * 0.002)).r;
  float n = n1 * 0.8 + n2 * 0.2;
  float cloud = smoothstep(0.38, 0.75, n);
  // The closed world: soft banks of cloud drifting over it, the land a darker shape beneath,
  // so the coasts still read, as on a map not yet opened.
  float land = texture2D(uLand, vUv).r;
  vec3 col = mix(vec3(0.6, 0.63, 0.63), vec3(0.92, 0.91, 0.87), cloud);
  col = mix(col, col * vec3(0.78, 0.76, 0.72), land * (1.0 - cloud * 0.7));
  gl_FragColor = vec4(col, m * mix(0.5, 0.88, cloud));
  #include <colorspace_fragment>
}`;

/**
 * opts: {lang: 'en'|'fr', small: bool, proj: {lon0, lat0, k, kx}}: the board's projection, so the
 * world lines up with America. Returns {group, mesh, fog, countries, names, pick(uv), select(id),
 * centre(id), name(c), setLang(lang), tick(seconds), dispose}.
 */
export async function buildAtlas(opts) {
  const { lon0, lat0, k, kx } = opts.proj;
  const lonX = (lon) => (lon - lon0) * kx;
  const latZ = (lat) => -(lat - lat0) * k;
  const json = (url) => fetch(url).then((r) => (r.ok ? r.json() : [])).catch(() => []);
  const [countries, rivers, relief] = await Promise.all([
    json('/atlas/countries.json'),
    json('/atlas/rivers.json'),
    loadImage('/atlas/relief.png'),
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
  function paint(selected) {
    g.fillStyle = '#34505c';
    g.fillRect(0, 0, W, H);
    g.strokeStyle = 'rgba(220, 230, 230, 0.1)';
    g.lineWidth = line;
    for (let lon = -180; lon <= 180; lon += 15) { g.beginPath(); g.moveTo(px(lon), 0); g.lineTo(px(lon), H); g.stroke(); }
    for (let lat = -75; lat <= 75; lat += 15) { g.beginPath(); g.moveTo(0, py(lat)); g.lineTo(W, py(lat)); g.stroke(); }
    for (const c of countries) {
      const p = paths.get(c.id);
      g.fillStyle = c.id === PLAYABLE ? '#2a2620' : c.id === selected ? '#b3ab98' : land;
      g.fill(p, 'evenodd');
      g.strokeStyle = c.id === selected ? '#121110' : 'rgba(30, 27, 22, 0.6)';
      g.lineWidth = (c.id === selected ? 2.4 : 0.8) * line;
      g.stroke(p);
    }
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
    tex.needsUpdate = true;
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 8;
  paint(null);

  const SW = 360 * kx;
  const SH = 180 * k;
  const geo = new THREE.PlaneGeometry(SW, SH);
  geo.rotateX(-Math.PI / 2);
  geo.translate(lonX(0), 0, latZ(0));
  const mat = new THREE.MeshStandardMaterial({ map: tex, roughness: 0.92 });
  let normalTex = null;
  if (relief) {
    normalTex = normalsFrom(relief);
    mat.normalMap = normalTex;
    mat.normalScale.set(2.2, 2.2);
  }
  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.y = -0.6;
  mesh.receiveShadow = true;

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
    mg.filter = `blur(${F / 90}px)`;
    mg.globalAlpha = 0.55;
    mg.lineWidth = F / 70;
    mg.stroke(usPath);
    mg.fill(usPath, 'evenodd');
    mg.filter = `blur(${F / 600}px)`;
    mg.globalAlpha = 1;
    mg.fill(usPath, 'evenodd');
    mg.filter = 'none';
  }
  const mask = new THREE.CanvasTexture(maskCanvas);
  // Land in white on black, softened: lets the fog shade the continents it hides.
  const landCanvas = document.createElement('canvas');
  landCanvas.width = F; landCanvas.height = F / 2;
  const lg = landCanvas.getContext('2d');
  lg.fillStyle = '#000';
  lg.fillRect(0, 0, F, F / 2);
  lg.fillStyle = '#fff';
  lg.filter = `blur(${F / 1400}px)`;
  {
    const fx = (lon) => ((lon + 180) / 360) * F;
    const fy = (lat) => ((90 - lat) / 180) * (F / 2);
    for (const c of countries) lg.fill(pathOf(c, fx, fy), 'evenodd');
  }
  lg.filter = 'none';
  const landTex = new THREE.CanvasTexture(landCanvas);
  const noise = cloudTexture();
  const fogUniforms = {
    uMask: { value: mask },
    uNoise: { value: noise },
    uLand: { value: landTex },
    uTime: { value: 0 },
    uScale: { value: new THREE.Vector2(3.2, 1.6) },
  };
  const fogMat = new THREE.ShaderMaterial({
    uniforms: fogUniforms,
    vertexShader: FOG_VERTEX,
    fragmentShader: FOG_FRAGMENT,
    transparent: true,
    depthWrite: false,
  });
  const fog = new THREE.Mesh(geo, fogMat);
  fog.position.y = 7;
  fog.renderOrder = 4;

  const group = new THREE.Group();
  group.add(mesh, fog);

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
    tex.dispose();
    normalTex?.dispose();
    fogMat.dispose();
    mask.dispose();
    noise.dispose();
    landTex.dispose();
  }

  return { group, mesh, fog, countries, names, pick, select: paint, centre, name, setLang, tick, dispose, hasRelief: !!relief };
}
