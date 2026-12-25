// Somebody comes home, somebody goes to bed, somebody watches the late show. The lit windows are part of
// the pictures of the fronts, so they are looked for there: a window that goes dark is a dark pane laid over it.
import * as THREE from 'three';
import { sheet } from '/js/brick.js';

/** The fronts that look at the player: [left, right, bottom, top, z, the piece of the sheet they show]. */
export function frontsOf(walls) {
  const fronts = [];
  const { p, t } = walls;
  for (let q = 0; q < p.length / 18; q++) {
    const [o, u] = [q * 18, q * 12];
    // Bottom left, bottom right, top right of the first half.
    const [x0, y0, z0, x1, , z1, , y1, z2] = p.slice(o, o + 9);
    if (x1 - x0 < 7 || y1 - y0 < 8 || Math.abs(z1 - z0) > 0.01 || Math.abs(z2 - z0) > 0.01) continue;
    fronts.push([x0, x1, y0, y1, z0, [t[u], t[u + 1], t[u + 4], t[u + 5]]]);
  }
  return fronts;
}

/** The lit windows in a piece of the picture, as shares of its width and height, from the bottom left. */
function litIn(image, [u0, v0, u1, v1], pen) {
  const [W, H] = [image.width, image.height];
  // A picture unpacked for the graphics card lies on its head (see `load` in brick.js).
  const head = image instanceof ImageBitmap;
  const [x, y, w, h] = [u0 * W, (head ? v0 : 1 - v1) * H, (u1 - u0) * W, (v1 - v0) * H].map(Math.round);
  const k = Math.min(1, 200 / w);
  const [cw, ch] = [Math.round(w * k), Math.round(h * k)];
  if (cw < 20 || ch < 20) return [];
  pen.canvas.width = cw; pen.canvas.height = ch;
  if (head) pen.setTransform(1, 0, 0, -1, 0, ch);
  pen.drawImage(image, x, y, w, h, 0, 0, cw, ch);
  const { data } = pen.getImageData(0, 0, cw, ch);
  const warm = new Uint8Array(cw * ch);
  for (let i = 0; i < warm.length; i++) warm[i] = data[i * 4] > 165 && data[i * 4 + 1] > 105 && data[i * 4 + 2] < data[i * 4] * 0.82 ? 1 : 0;
  const found = [];
  const todo = [];
  for (let i = 0; i < warm.length; i++) {
    if (warm[i] !== 1) continue;
    let [l, r, a, b, n] = [cw, 0, ch, 0, 0];
    todo.push(i);
    warm[i] = 2;
    while (todo.length) {
      const at = todo.pop();
      const [px, py] = [at % cw, Math.floor(at / cw)];
      l = Math.min(l, px); r = Math.max(r, px); a = Math.min(a, py); b = Math.max(b, py); n++;
      // Over a bar of the frame and on: the panes of one window go out together.
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2]]) {
        const [qx, qy] = [px + dx, py + dy];
        const to = qy * cw + qx;
        if (qx >= 0 && qy >= 0 && qx < cw && qy < ch && warm[to] === 1) { warm[to] = 2; todo.push(to); }
      }
    }
    const [bw, bh] = [r - l + 1, b - a + 1];
    // Not a shop window, not a sign, not a bulb.
    if (bw < 5 || bh < 6 || bw > cw * 0.24 || bh > ch * 0.3 || n < bw * bh * 0.55 || b > ch * 0.72) continue;
    found.push([l / cw, 1 - (b + 1) / ch, (r + 1) / cw, 1 - a / ch]);
  }
  return found;
}

/** Up to `most` of the lit windows of these fronts get a life of their own, once the picture is there. */
export function makeWindows({ air, keep, rand, fronts, most }) {
  const { t, ready } = sheet(true);
  ready.then(async (ok) => {
    if (!ok) return;
    // The streets are shown first.
    await new Promise((done) => setTimeout(done, 1500));
    const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    const known = new Map();
    const all = [];
    for (const [x0, x1, y0, y1, z, part] of fronts) {
      const key = part.join();
      if (!known.has(key)) {
        // One front at a time, so the streets keep moving.
        await new Promise((done) => setTimeout(done, 0));
        known.set(key, litIn(t.image, part, pen));
      }
      for (const [l, b, r, a] of known.get(key)) all.push([x0 + (x1 - x0) * l, y0 + (y1 - y0) * b, x0 + (x1 - x0) * r, y0 + (y1 - y0) * a, z + 0.08]);
    }
    const p = []; const own = [];
    for (let n = 0; n < most && all.length; n++) {
      const [[l, b, r, a, z]] = all.splice(Math.floor(rand() * all.length), 1);
      const life = [rand(), 14 + rand() * 40, rand() < 0.3 ? 1 : 0];
      for (const [x, y] of [[l, b], [r, b], [r, a], [l, b], [r, a], [l, a]]) { p.push(x, y, z); own.push(...life); }
    }
    if (!p.length) return;
    const geo = keep(new THREE.BufferGeometry());
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3));
    geo.setAttribute('own', new THREE.BufferAttribute(new Float32Array(own), 3));
    air.mount(geo, keep(new THREE.ShaderMaterial({
      transparent: true, depthWrite: false, uniforms: air.uniforms, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -4,
      // own: where in its evening the window is, how long that is, and whether a television is on.
      vertexShader: `attribute vec3 own; uniform float time; uniform vec2 far; varying vec4 tone;
        float roll(float n) { return fract(sin(n * 91.7) * 4375.5); }
        void main() {
          float k = fract(time / own.y + own.x);
          float dark = step(0.45, k);
          float show = 0.5 + 0.5 * mix(roll(floor(time * 3.0) + own.x * 50.0), roll(floor(time * 3.0) + 1.0 + own.x * 50.0), fract(time * 3.0));
          vec4 eye = viewMatrix * vec4(position, 1.0);
          tone = vec4(mix(vec3(0.1, 0.1, 0.19), vec3(0.32, 0.5, 0.86) * show, own.z), dark * 0.92 * (1.0 - smoothstep(far.x, far.y, -eye.z)));
          gl_Position = projectionMatrix * eye;
        }`,
      fragmentShader: 'varying vec4 tone; void main() { if (tone.a < 0.01) discard; gl_FragColor = tone; }',
    })), 1);
  });
}
