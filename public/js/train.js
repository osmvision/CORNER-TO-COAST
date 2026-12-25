// The elevated line behind the player's streets: green iron over the asphalt, and every half minute a
// painted train that throws its windows on the street below.
import * as THREE from 'three';
import { HALO, POOL } from '/js/air.js';

const DECK = 15;
const [LONG, CARS] = [27, 5];
const TRAIN = LONG * CARS;
/** From one end of its way to the other, out of sight at both. */
const SPAN = 250;
const SPEED = 44;
const EVERY = 26;

/** Two sides of a carriage: silver, lit windows, and whatever the neighbourhood wrote on it at night. */
function coat(keep) {
  const c = document.createElement('canvas');
  c.width = 512; c.height = 256;
  const g = c.getContext('2d');
  g.lineJoin = g.lineCap = 'round';
  const inks = [['#ff3fa4', '#ffd23a', '#2a1450'], ['#35d0e8', '#ff6a2a', '#10204a']];
  const names = ['KOZE', 'BRIX9', 'LUMA', 'DUZZO'];
  inks.forEach(([fill, second, edge], n) => {
    const y = n * 128;
    g.fillStyle = '#8d93a3'; g.fillRect(0, y, 512, 128);
    g.fillStyle = '#6d7384'; for (let i = 0; i < 4; i++) g.fillRect(0, y + 76 + i * 12, 512, 3);
    // The writing goes from the wheels up, letter against letter, no two on one line.
    for (const [px, name, lean] of [[24, names[n * 2], -0.1], [272, names[n * 2 + 1], 0.08]]) {
      [...name].forEach((letter, i) => {
        const wide = 200 / name.length;
        g.save();
        g.translate(px + (i + 0.5) * wide, y + 82 + (i % 2 ? 7 : -5));
        g.rotate(lean + (i % 2 ? 0.1 : -0.07));
        g.scale((wide * 1.12) / 60, 1.25);
        g.font = '900 78px Impact, "Arial Black", sans-serif';
        g.textAlign = 'center'; g.textBaseline = 'middle';
        for (const [thick, ink] of [[26, edge], [12, second]]) { g.lineWidth = thick; g.strokeStyle = ink; g.strokeText(letter, 0, 0); }
        g.fillStyle = fill; g.fillText(letter, 0, 0);
        g.restore();
      });
    }
    for (let i = 0; i < 10; i++) {
      const door = i % 3 === 1;
      const x = 14 + i * 50;
      if (door) { g.fillStyle = '#4b5061'; g.fillRect(x - 3, y + 14, 40, 112); }
      g.fillStyle = (i * 5 + n) % 7 === 3 ? '#8a7048' : '#ffe2a0';
      g.fillRect(x, y + 20, 34, door ? 46 : 32);
    }
    g.fillStyle = '#3a3f4e'; g.fillRect(0, y, 512, 6); g.fillRect(0, y + 122, 512, 6);
  });
  const t = keep(new THREE.CanvasTexture(c));
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 4;
  return t;
}

/** `z` is the middle of the street it runs over; `posts` are where its legs may stand. */
export function makeTrain({ scene, keep, kit, z, from, to, posts, glows, clock }) {
  const [iron, dark] = [0x55806f, 0x33443f];
  const mid = (from + to) / 2;
  for (const x of posts) {
    for (const s of [-1, 1]) {
      kit.box(0.9, DECK - 2, 0.9, iron, x, 0.1, z + s * 5.7);
      kit.box(1.7, 0.9, 1.7, dark, x, 0.1, z + s * 5.7);
      kit.beam([x, DECK - 5.4, z + s * 5.7], [x, DECK - 1.8, z + s * 2.6], 0.28, iron);
    }
    kit.box(0.8, 1.4, 12.6, iron, x, DECK - 2.4, z);
  }
  for (const s of [-1, 1]) {
    kit.box(to - from, 1.7, 0.5, iron, mid, DECK - 1.9, z + s * 4.4);
    kit.box(to - from, 0.18, 0.3, 0xc9ccd6, mid, DECK + 0.1, z + s * 1.5);
    kit.box(to - from, 0.2, 0.2, iron, mid, DECK + 1.5, z + s * 4.6);
  }
  kit.box(to - from, 0.35, 8.6, dark, mid, DECK - 0.3, z);
  for (let x = from; x <= to; x += 6) for (const s of [-1, 1]) kit.box(0.2, 1.6, 0.2, iron, x, DECK, z + s * 4.6);

  const p = []; const t = []; const c = [];
  const quad = (a, b, d, e, uv, shade) => {
    const [u0, v0, u1, v1] = uv;
    for (const [q, u, v] of [[a, u0, v0], [b, u1, v0], [d, u1, v1], [a, u0, v0], [d, u1, v1], [e, u0, v1]]) { p.push(...q); t.push(u, v); c.push(shade, shade, shade); }
  };
  const [h, w] = [6.4, 2.7];
  for (let i = 0; i < CARS; i++) {
    const [l, r] = [-TRAIN / 2 + i * LONG + 0.5, -TRAIN / 2 + (i + 1) * LONG - 0.5];
    const v = i % 2 ? 0 : 0.5;
    quad([l, 0, w], [r, 0, w], [r, h, w], [l, h, w], [0, v, 1, v + 0.5], 1);
    quad([r, 0, -w], [l, 0, -w], [l, h, -w], [r, h, -w], [0, v, 1, v + 0.5], 1);
    // Roof and ends: the plain grey strip along the top of the picture.
    const grey = [0.01, v + 0.48, 0.02, v + 0.49];
    quad([l, h, w], [r, h, w], [r - 0.6, h + 0.8, 0], [l + 0.6, h + 0.8, 0], grey, 2.1);
    quad([r, h, -w], [l, h, -w], [l + 0.6, h + 0.8, 0], [r - 0.6, h + 0.8, 0], grey, 1.3);
    quad([r, 0, w], [r, 0, -w], [r, h, -w], [r, h, w], grey, 1.6);
    quad([l, 0, -w], [l, 0, w], [l, h, w], [l, h, -w], grey, 1.6);
  }
  const geo = keep(new THREE.BufferGeometry());
  for (const [name, list, size] of [['position', p, 3], ['uv', t, 2], ['color', c, 3]]) geo.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
  // It is drawn after the mist and shines through it, then fades away on both sides.
  const mesh = new THREE.Mesh(geo, keep(new THREE.ShaderMaterial({
    transparent: true, side: THREE.DoubleSide, uniforms: { map: { value: coat(keep) }, mid: { value: mid } },
    vertexShader: 'attribute vec3 color; uniform float mid; varying vec2 t; varying float shade; varying float near; void main() { vec4 p = modelMatrix * vec4(position, 1.0); t = uv; shade = color.r; near = 1.0 - smoothstep(65.0, 140.0, abs(p.x - mid)); gl_Position = projectionMatrix * viewMatrix * p; }',
    fragmentShader: 'uniform sampler2D map; varying vec2 t; varying float shade; varying float near; void main() { gl_FragColor = vec4(texture2D(map, t).rgb * shade * 0.8, near); #include <colorspace_fragment> }'.replace(' #include <colorspace_fragment> ', '\n#include <colorspace_fragment>\n'),
  })));
  mesh.frustumCulled = false;
  mesh.renderOrder = 21;
  scene.add(mesh);

  const wash = Array.from({ length: CARS }, () => [
    glows.add(HALO, 0, 0, 0, 40, 20, 0xffb868, 0.4, { soft: 1 }),
    glows.add(POOL, 0, 0, 0, 34, 34, 0xffb060, 0.5),
  ]);
  const eyes = glows.add(HALO, 0, 0, 0, 13, 13, 0xfff0c8, 0.95);
  const spark = glows.add(HALO, 0, 0, 0, 16, 16, 0x8fc4ff, 1);
  return () => {
    // The first one comes by soon after the map opens.
    const time = clock.value + 3.2;
    const way = Math.floor(time / EVERY) % 2 ? -1 : 1;
    const x = way * (-SPAN + (time % EVERY) * SPEED);
    mesh.visible = Math.abs(x) < SPAN + TRAIN;
    mesh.position.set(x, DECK + 0.5 + Math.sin(time * 21) * 0.04, z);
    wash.forEach(([band, pool], i) => {
      const at = x - TRAIN / 2 + (i + 0.5) * LONG;
      const near = 1 - THREE.MathUtils.smoothstep(Math.abs(at - mid), 65, 140);
      glows.dim(band, near);
      glows.dim(pool, near);
      glows.move(band, at, DECK + 4.6, z + 3);
      glows.move(pool, at, 1.9, z + 11);
    });
    glows.dim(eyes, 1 - THREE.MathUtils.smoothstep(Math.abs(x + (way * TRAIN) / 2 - mid), 65, 140));
    glows.move(eyes, x + (way * TRAIN) / 2, DECK + 2.6, z + 1);
    // Where the shoe leaves the third rail.
    const lit = Math.sin(time * 31) * Math.sin(time * 7.3) > 0.62 && mesh.visible;
    glows.move(spark, x - way * TRAIN * 0.28, DECK + 0.4, z + 3.4);
    glows.dim(spark, lit ? 1 : 0);
  };
}
