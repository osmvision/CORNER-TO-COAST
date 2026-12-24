// Rob a place: you are inside, the bag is open, and every noise burns the fuse a little shorter.
// Take what you dare and be back at the door before the bell. The four gestures are the same
// everywhere; the room, what is worth taking and who is on watch are data (ROOMS, WHO).
// Contract: play(host, opts) -> { bag: 0..160, seen: 0..3, caught } | null.

import { INK, PAPER, RED, GOLD, THINGS, pen, room, watcher, beam, beamAt, you, sticker } from './heist-art.js';
import { cast, ready } from './puppet.js';

// ── The places ── things: [what, x, y, gesture, share of an average haul, noise it makes anyway,
// 'low' when its price hangs in front because something stands on top]

export const ROOMS = {
  bar: { who: 'old', at: [222, 5], wall: '#a8603f', floor: '#4a2f1c', skin: 'brick', things: [
    ['till', 124, -56, 'tap', 26, 0.04], ['whisky', 206, -106, 'slide', 34, 0.03], ['jukebox', 326, 0, 'hold', 44, 0.07], ['safe', 326, -114, 'dial', 66, 0.03]] },
  gym: { who: 'old', at: [218, 5], wall: '#c4a568', floor: '#6b4a2a', skin: 'brick', things: [
    ['gate', 116, 0, 'tap', 40, 0.03], ['trophies', 116, -108, 'slide', 14, 0.08], ['locker', 328, 0, 'hold', 50, 0.06], ['belt', 212, -104, 'slide', 64, 0.03]] },
  garage: { who: 'dog', at: [264, 7], wall: '#8b9791', floor: '#3d4040', skin: 'sheet', things: [
    ['tin', 134, -44, 'hold', 24, 0.03], ['radios', 124, -110, 'tap', 36, 0.03], ['engine', 246, -76, 'hold', 66, 0.08], ['rims', 324, -84, 'slide', 44, 0.05]] },
  docks: { who: 'dog', at: [246, 7], wall: '#6f8ba0', floor: '#3a4148', skin: 'sheet', things: [
    ['fish', 118, -52, 'tap', 24, 0.02], ['crate', 118, 0, 'hold', 32, 0.05, 'low'], ['video', 184, -104, 'slide', 46, 0.04], ['bales', 326, -62, 'hold', 66, 0.05]] },
  numbers: { who: 'bouncer', at: [264, 0], wall: '#6f8a63', floor: '#3b2414', skin: 'paper', things: [
    ['table', 134, 0, 'tap', 40, 0.03], ['cigar', 106, -106, 'slide', 24, 0.02], ['board', 190, -98, 'dial', 62, 0.04], ['desk', 325, 0, 'hold', 44, 0.05]] },
  club: { who: 'bouncer', at: [266, 0], wall: '#8f2f4c', floor: '#2a1622', skin: 'velvet', things: [
    ['till', 122, -54, 'tap', 28, 0.04], ['bucket', 200, 0, 'slide', 36, 0.03], ['safe', 184, -106, 'dial', 60, 0.03], ['smokes', 330, 0, 'hold', 46, 0.06]] },
  pawn: { who: 'camera', at: [270, -172], wall: '#8478a3', floor: '#3a2d3f', skin: 'paper', things: [
    ['rings', 128, -50, 'slide', 42, 0.02], ['watches', 206, -50, 'tap', 34, 0.03], ['guitar', 116, -94, 'slide', 14, 0.09], ['bigsafe', 322, 0, 'dial', 80, 0.03]] },
  wash: { who: 'camera', at: [304, -166], wall: '#a9c6bd', floor: '#56706c', skin: 'tiles', things: [
    ['washer', 118, 0, 'hold', 44, 0.05], ['shirts', 206, -92, 'tap', 30, 0.02], ['cart', 204, 0, 'slide', 34, 0.04], ['safe', 330, 0, 'dial', 60, 0.03]] },
};
/** Who hears what: how much time and noise count, and what else there is to watch. */
const WHO = {
  old: { time: 0.92, noise: 1.1, turn: 'snore' },
  dog: { time: 0.72, noise: 1.35 },
  bouncer: { time: 0.86, noise: 0.95, turn: 'window' },
  camera: { time: 0.92, noise: 0.7, turn: 'beam' },
};
const ROUND = { tap: 9, hold: 9.5, dial: 16, slide: 14 };
const DOOR = 30; // where the way out is
const WALK = 150;
const MOST = 160;
export const RED_ZONE = 0.8; // from here the bell can go at any moment
// A crew member steps in once. The same traits as in a standoff.
const HELP = { Muscle: 'push', Hothead: 'push', Smart: 'hush', Careful: 'hush', Driver: 'out', Greedy: 'more', Loyal: 'shield' };

const clamp = (x, a, b) => Math.max(a, Math.min(b, x));
function rngOf(seed) {
  let a = (seed >>> 0) || 1;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// ── The rules, without any drawing: also played by the test's simulated robbers ──

export function create({ seed = 1, odds = 50, level = 'medium', trade = 'bar' } = {}) {
  const r = rngOf(seed), rm = ROOMS[trade] || ROOMS.bar, who = WHO[rm.who];
  const ease = { easy: 1.25, medium: 1, hard: 0.85 }[level] ?? 1, o = clamp(odds, 8, 92) / 100;
  const s = {
    r, who: rm.who, turn: who.turn, ease, t: 0, alarm: 0, bag: 0, x: DOOR + 14, dir: 1, walking: false, goal: null, job: null, over: false, caught: false,
    // Better odds buy time and thicker walls. The bell itself sits somewhere in the red.
    burn: who.time / (15 + 55 * o), ear: who.noise * (1.7 - 1.35 * o), snap: 0.81 + r() * 0.19,
    look: 0, beam: 0, calm: false, watched: false, quiet: 0, busy: 0, more: false, push: false, shield: false, chase: 0, off: r() * 5, slips: 0, got: null, noise: 0, click: false,
  };
  s.things = rm.things.map(([name, x, y, kind, worth, loud]) => ({
    name, x, y, kind, loud, left: 1, worth: worth * (0.88 + r() * 0.24),
    // What is worth more takes longer: more rounds, or a heavier thing to pull.
    n: Math.max(2, Math.round(worth / ROUND[kind])), heavy: clamp(worth / 28, 0.6, 2.2),
  }));
  const all = s.things.reduce((a, t) => a + t.worth, 0);
  s.things.forEach((t) => { t.worth *= 168 / all; });
  return s;
}

/** 0 asleep, 1 stirring, 2 awake, 3 up. */
export const stage = (s) => (s.caught || s.alarm >= RED_ZONE ? 3 : s.alarm >= 0.55 ? 2 : s.alarm >= 0.28 ? 1 : 0);

function noise(s, n) {
  s.alarm += n * s.ear * (s.quiet > 0 || s.calm ? 0.45 : s.watched ? 1.5 : 1);
  s.noise = Math.max(s.noise, n);
}
function slip(s, n = 0.075) { s.slips += 1; noise(s, n); }

function pay(s, part) {
  const j = s.job, t = s.things[j.i], n = t.worth * part * (j.more ? 1.5 : 1);
  s.bag = Math.min(MOST, s.bag + n);
  t.left = Math.max(0, t.left - part);
  s.got = { n, x: t.x, y: t.y, h: THINGS[t.name][1] };
}
function step1(s) {
  const j = s.job;
  j.done += 1;
  s.click = true;
  pay(s, 1 / j.n);
  if (j.done >= j.n) { noise(s, s.things[j.i].loud * 1.5); s.things[j.i].left = 0; s.job = null; } else deal(s);
}
/** The next round of the gesture. */
function deal(s) {
  const j = s.job, r = s.r;
  if (j.kind === 'tap') { j.z = 0.2 + r() * 0.6; j.w = (0.18 - j.done * 0.022) * s.ease; j.speed = 0.8 + j.done * 0.16; }
  if (j.kind === 'hold') { j.f = 0; j.on = false; j.w = 0.16 * s.ease; j.z = 0.56 + r() * 0.28; j.speed = 0.5 + r() * 0.16; }
  if (j.kind === 'dial') { j.side = -(j.side || (r() < 0.5 ? 1 : -1)); j.goal = j.a + j.side * (110 + r() * 130); j.dwell = 0; }
}
function open(s, i) {
  const t = s.things[i], n = t.n, done = Math.round((1 - t.left) * n);
  s.job = { i, kind: t.kind, n, done, more: s.more, p: 0, way: 1, a: s.r() * 360, v: 0, cool: 0, rough: [] };
  s.more = false;
  if (t.kind === 'slide') { s.job.p = done / n; const a = 0.14 + s.r() * 0.18; s.job.rough = [[a, a + 0.15], [a + 0.38, a + 0.53]]; }
  deal(s);
}

export function go(s, i) {
  if (s.over || s.chase || (i !== 'door' && !s.things[i]?.left) || (s.job && s.job.i === i)) return;
  s.job = null;
  s.goal = i;
}
export function press(s) {
  const j = s.job;
  if (!j || s.over) return;
  s.busy = 0.4;
  if (j.kind === 'tap') { if (Math.abs(j.p - j.z) <= j.w / 2 + 0.012) step1(s); else slip(s); }
  if (j.kind === 'hold') j.on = true;
}
export function release(s) {
  const j = s.job;
  if (j?.kind !== 'hold' || !j.on) return;
  j.on = false;
  if (Math.abs(j.f - j.z) <= j.w / 2 + 0.012) step1(s);
}
/** Turns the dial, in degrees. */
export function turn(s, d) {
  const j = s.job;
  if (j?.kind !== 'dial') return;
  s.busy = 0.25;
  j.a += d;
  j.v += Math.abs(d);
}
/** Pulls the thing to `p`, 0 to 1. */
export function pull(s, p) {
  const j = s.job;
  if (j?.kind !== 'slide') return;
  const d = clamp(p, 0, 1) - j.p;
  if (d <= 0) return;
  s.busy = 0.25;
  j.p += d;
  j.v += d;
}
/** How fast the hand goes, smoothed the same way at 60 or at 20 pictures a second. */
function pace(j, dt) { j.fast = (j.fast || 0) * Math.exp(-dt / 0.16) + j.v / 0.16; j.v = 0; }
export const isRough = (j) => j.rough.some(([a, b]) => j.p > a - 0.02 && j.p < b);

export function help(s, trait) {
  const h = HELP[trait];
  if (h === 'push') s.push = true;
  if (h === 'more') { if (s.job) s.job.more = true; else s.more = true; }
  if (h === 'hush') { s.alarm = Math.max(0, s.alarm - 0.24); s.quiet = 7; }
  if (h === 'out') { s.over = true; s.job = null; }
  if (h === 'shield') s.shield = true;
  return h;
}

export function step(s, dt) {
  if (s.over) return;
  s.got = null; s.noise = 0; s.click = false;
  s.t += dt;
  s.busy = Math.max(0, s.busy - dt);
  s.quiet = Math.max(0, s.quiet - dt);
  // Who is looking, and when.
  const t = s.t + s.off;
  s.calm = s.turn === 'snore' && stage(s) < 2 && t % 5.4 < 3.4;
  if (s.turn === 'window') { const k = t % 7.6; s.look = k < 5 ? 0 : k < 5.7 ? (k - 5) / 0.7 : k < 7.2 ? 1 : (7.6 - k) / 0.4; s.watched = s.look > 0.9; }
  if (s.turn === 'beam') { s.beam = Math.sin(t * 0.72); s.watched = Math.abs(beamAt(s.beam) - s.x) < 40; }
  if (s.quiet > 0) s.watched = false;

  if (s.goal !== null) {
    const g = s.goal === 'door' ? DOOR : Math.max(74, s.things[s.goal].x - 34), d = g - s.x, far = WALK * (1 - 0.4 * (s.bag / MOST)) * (s.chase ? 1.25 : 1) * dt;
    s.walking = Math.abs(d) > far;
    if (d) s.dir = Math.sign(d);
    s.x = s.walking ? s.x + Math.sign(d) * far : g;
    if (!s.walking) { const i = s.goal; s.goal = null; if (i === 'door') { s.over = true; return; } s.dir = 1; open(s, i); }
  }
  const j = s.job;
  if (j) {
    if (s.push) { s.push = false; const t2 = s.things[j.i]; pay(s, t2.left); noise(s, 0.05); t2.left = 0; s.job = null; s.click = true; } else if (j.kind === 'tap') {
      j.p += j.way * j.speed * dt;
      if (j.p > 1 || j.p < 0) { j.p = clamp(j.p, 0, 1); j.way = -j.way; }
    } else if (j.kind === 'hold') {
      if (j.on) { s.busy = 0.2; j.f += j.speed * (0.55 + j.f) * dt; if (j.f > Math.min(1, j.z + j.w / 2 + 0.09)) { j.on = false; j.f = 0; slip(s, 0.09); } } else j.f = Math.max(0, j.f - 1.6 * dt);
    } else if (j.kind === 'dial') {
      pace(j, dt); j.cool = Math.max(0, j.cool - dt);
      if (j.fast > 400 && !j.cool) { j.cool = 0.7; slip(s, 0.05); }
      j.near = clamp(1 - Math.abs(j.goal - j.a) / 70, 0, 1);
      j.dwell = Math.abs(j.goal - j.a) < 8.5 * s.ease ? j.dwell + dt : 0;
      if (j.dwell > 0.34) step1(s);
    } else {
      pace(j, dt); j.cool = Math.max(0, j.cool - dt);
      // The red asks for a slower hand, with a moment to slow down.
      j.most = (j.most ?? 0.38) + ((isRough(j) ? 0.14 : 0.38) - (j.most ?? 0.38)) * Math.min(1, dt * 6);
      j.strain = (j.fast * s.things[j.i].heavy) / j.most;
      if (j.strain > 1 && !j.cool) { j.cool = 0.65; slip(s, 0.06); }
      if (j.p >= (j.done + 1) / j.n - 0.001) step1(s);
    }
  }
  if (s.watched && s.busy > 0) s.alarm += 0.085 * dt;
  s.alarm += s.burn * dt;
  if (s.chase) { s.chase -= dt; if (s.chase <= 0) s.over = s.caught = true; } else if (s.alarm >= s.snap) {
    if (s.shield) { s.chase = 3.4; s.job = null; s.goal = 'door'; } else { s.over = s.caught = true; s.job = null; }
  }
  s.alarm = Math.min(1, s.alarm);
}

export const result = (s) => ({ bag: Math.round(s.bag), seen: stage(s), caught: s.caught });

/** What walking out right now would bring. Closing the game, or the page, is exactly that. */
export function wayOut(s) {
  if (s.over) return result(s);
  const c = { ...s, job: null, goal: 'door' };
  for (let i = 0; i < 900 && !c.over; i++) step(c, 1 / 60);
  return result(c);
}

// ── The screen ──

const T = {
  en: {
    intro: ['Every noise burns the fuse. If it rings, you lose the bag.', 'Touch what you want to take, then leave by the door.'],
    idle: 'Touch what you want to take.', more: 'One more, or the door?', red: 'It can ring any second!', home: 'Out. Now.', run: 'It rings! The door is still open: run!',
    how: { tap: 'Tap when the needle is on the gold.', hold: 'Hold, then let go on the gold.', dial: 'Turn. Stop where it glows.', slide: 'Pull it slowly. Even slower on the red.' },
    turn: { window: 'He is looking in. Hands off!', beam: 'The camera sees you. Hands off!', snore: 'He is snoring. Go on.' },
    watch: { old: 'An old man asleep', dog: 'A sleeping dog', bouncer: 'A bouncer behind the door', camera: 'A camera' },
    fuse: 'Alarm', door: 'Walk out', out: (m) => `Get out with ${m}`, noise: ['CLANG!', 'CRACK!'],
    tags: { push: 'Does one for you', hush: 'Calms it down', out: 'Gets you out', more: 'Second bag', shield: 'Holds the door' },
    helps: { push: 'does this one for you', hush: 'covers the noise', more: 'fills a second bag', shield: 'will hold the door when it rings' },
    clean: 'Out clean', close: 'Just in time', none: 'Empty hands', caught: 'Caught', lost: 'The bag stays there', nothing: 'You take nothing home', why: 'One too many.', gone: 'Everybody is out.',
  },
  fr: {
    intro: ['Chaque bruit brûle la mèche. Si ça sonne, tu perds le sac.', 'Touche ce que tu veux prendre, puis sors par la porte.'],
    idle: 'Touche ce que tu veux prendre.', more: 'Encore un, ou la porte\u00a0?', red: 'Ça peut sonner à tout moment\u00a0!', home: 'Dehors. Vite.', run: 'Ça sonne\u00a0! La porte tient encore\u00a0: cours\u00a0!',
    how: { tap: 'Touche quand l’aiguille est sur l’or.', hold: 'Appuie, puis lâche sur l’or.', dial: 'Tourne. Arrête-toi quand ça brille.', slide: 'Tire doucement. Encore plus sur le rouge.' },
    turn: { window: 'Il regarde. Ne touche à rien\u00a0!', beam: 'La caméra te voit. Ne touche à rien\u00a0!', snore: 'Il ronfle. Vas-y.' },
    watch: { old: 'Un vieux qui dort', dog: 'Un chien qui dort', bouncer: 'Un videur derrière la porte', camera: 'Une caméra' },
    fuse: 'Alarme', door: 'Sortir', out: (m) => `Sortir avec ${m}`, noise: ['CLING\u00a0!', 'CRAC\u00a0!'],
    tags: { push: 'En fait un pour toi', hush: 'Calme le jeu', out: 'Te sort de là', more: 'Deuxième sac', shield: 'Tient la porte' },
    helps: { push: 's’occupe de celui-là', hush: 'couvre le bruit', more: 'remplit un deuxième sac', shield: 'tiendra la porte quand ça sonnera' },
    clean: 'Ni vu ni connu', close: 'De justesse', none: 'Les mains vides', caught: 'La main dans le sac', lost: 'Et le sac reste là-bas', nothing: 'Tu ne rapportes rien', why: 'Un de trop.', gone: 'Tout le monde est dehors.',
  },
};

const DOOR_ICON = '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M11 3h9v18h-9M14 12H3M7 8l-4 4 4 4"/></svg>';
const CSS = `
.pl-heist{position:absolute;inset:0;display:grid;grid-template-rows:auto minmax(0,1fr) auto;overflow:hidden;background:var(--ink,#121110);color:var(--paper,#f6f1e3);font:400 16px/1.3 var(--body,Georgia,serif);touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;padding:env(safe-area-inset-top,0) 0 env(safe-area-inset-bottom,0)}
.pl-heist *{box-sizing:border-box}
.pl-heist button{margin:0;border-radius:0;cursor:pointer;letter-spacing:0;text-transform:none;box-shadow:none;touch-action:none}
.pl-heist-top{padding:8px 128px 8px 10px;position:relative;z-index:2}
.pl-heist-sign{min-height:52px;display:flex;align-items:center;gap:9px;padding:5px 10px 5px 8px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-bottom:5px solid var(--gang)}
.pl-heist-sign img{width:38px;height:38px;flex:none}
.pl-heist-sign b{display:block;font:italic 900 19px/1.05 var(--display,Georgia,serif);overflow-wrap:anywhere}
.pl-heist-sign span{display:block;font:700 13px/1.2 var(--label,sans-serif)}
.pl-heist-scene{position:relative;min-height:0;overflow:hidden}
.pl-heist canvas{display:block;width:100%;height:100%}
.pl-heist-scene canvas{position:absolute;inset:0}
.pl-heist button.pl-heist-it{position:absolute;min-width:48px;min-height:48px;padding:0;border:0;background:none;color:var(--ink,#121110)}
.pl-heist-it span{position:absolute;left:50%;bottom:calc(100% - 9px);transform:translateX(-50%) rotate(-3deg);padding:3px 6px;white-space:nowrap;background:var(--paper,#f6f1e3);border:2px solid var(--ink,#121110);font:900 13px/1 var(--label,sans-serif)}
.pl-heist-it.low span{bottom:-6px}
.pl-heist-it.on span{background:var(--gold2,#ffd98a)}
.pl-heist button.pl-heist-it:disabled{opacity:1;pointer-events:none}
.pl-heist-it:disabled span{display:none}
.pl-heist.bang .pl-heist-it.on span{visibility:hidden}
.pl-heist-low{position:relative;z-index:2;display:grid;gap:8px;width:100%;max-width:600px;margin:0 auto;padding:8px 10px 10px}
.pl-heist-work{height:clamp(148px,25vh,214px);display:grid;grid-template-rows:auto minmax(0,1fr);background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-bottom:6px solid var(--gold,#e3ac2e);overflow:hidden}
.pl-heist-work p{margin:0;min-height:32px;padding:7px 12px 2px;font:800 15px/1.2 var(--label,sans-serif);text-align:center;text-wrap:balance}
.pl-heist-work p.bad{background:var(--red,#c8201a);color:var(--paper,#f6f1e3);padding-bottom:6px}
.pl-heist-work p.good{background:var(--gold2,#ffd98a);padding-bottom:6px}
.pl-heist-work.idle{grid-template-rows:1fr 0}
.pl-heist-work.idle p{display:grid;align-content:center;gap:8px;padding:8px 18px;font:italic 900 21px/1.15 var(--display,Georgia,serif)}
.pl-heist-work.idle.intro p{font-size:18px}
.pl-heist-work div{position:relative;min-height:0}
.pl-heist button.pl-heist-door{min-height:56px;padding:0 14px;display:flex;align-items:center;justify-content:center;gap:10px;border:0;border-bottom:6px solid #7d1410;transition:none;background:var(--red,#c8201a);color:var(--paper,#f6f1e3);font:900 18px/1.05 var(--label,sans-serif)}
.pl-heist-door svg{width:26px;height:26px;flex:none}
.pl-heist-door.go{animation:pl-heist-go .7s step-end infinite}
.pl-heist.still .pl-heist-door.go{animation:none;outline:3px solid var(--gold2,#ffd98a)}
@keyframes pl-heist-go{50%{background:var(--gold2,#ffd98a);color:var(--ink,#121110)}}
.pl-heist-crew{display:grid;grid-auto-flow:column;grid-auto-columns:1fr;gap:8px}
.pl-heist-crew button{min-height:48px;min-width:0;padding:0 4px 0 0;display:flex;align-items:center;gap:6px;text-align:left;background:none;color:inherit;border:1.5px solid rgba(246,241,227,.5)}
.pl-heist-crew i{width:34px;align-self:stretch;flex:none;background:#cdbf9c 50% 12%/205% no-repeat}
.pl-heist-crew button>span:first-child{padding-left:8px}
.pl-heist-crew b{display:block;font:800 14px/1.1 var(--label,sans-serif)}
.pl-heist-crew span{display:block;font:600 13px/1.1 var(--label,sans-serif)}
.pl-heist-crew.used button:not(.in){opacity:.35}
.pl-heist-crew button.in{background:var(--gold2,#ffd98a);color:var(--ink,#121110)}
.pl-heist button:focus-visible{outline:3px solid var(--gold2,#ffd98a);outline-offset:2px}
.pl-heist-end{position:absolute;z-index:3;left:50%;top:40%;transform:translate(-50%,-50%) rotate(-4deg);width:min(320px,84%);padding:14px 18px 16px;text-align:center;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:4px solid var(--ink,#121110);box-shadow:8px 8px 0 var(--ink,#121110)}
.pl-heist:not(.still) .pl-heist-end{animation:pl-heist-in .22s cubic-bezier(.2,1.3,.4,1) backwards}
@keyframes pl-heist-in{from{transform:translate(-50%,-50%) rotate(-10deg) scale(1.6);opacity:0}}
.pl-heist-end b{display:block;font:italic 900 32px/1.02 var(--display,Georgia,serif);text-wrap:balance}
.pl-heist-end.bad b{color:var(--red-text,#9e1711)}
.pl-heist-end span{display:block;margin-top:6px;font:900 21px/1.2 var(--label,sans-serif)}
.pl-heist-end.bad span{font-size:17px}
@media (max-width:374px){.pl-heist-crew i{width:26px}.pl-heist-crew button{gap:4px}}
@media (orientation:landscape) and (max-height:520px){.pl-heist{grid-template:auto minmax(0,1fr)/minmax(0,1fr) minmax(300px,44%)}.pl-heist-top{padding:4px 10px}.pl-heist-sign{min-height:44px}.pl-heist-sign img{width:30px;height:30px}.pl-heist-low{grid-column:2;grid-row:1/3;align-content:end;padding-top:58px}.pl-heist-work{height:auto;min-height:130px}.pl-heist-low{grid-template-rows:minmax(0,1fr) auto auto}.pl-heist button.pl-heist-door{min-height:48px}}
@media (min-width:700px) and (min-height:521px){.pl-heist-top{width:100%;max-width:600px;margin:0 auto;padding-right:10px}}
`;

const KEEP = 'ctc_heist'; // a robbery that was left open: the page was closed in the middle
const keep = (v) => { try { if (v) localStorage.setItem(KEEP, JSON.stringify(v)); else localStorage.removeItem(KEEP); } catch { /* private browsing */ } };
const kept = () => { try { return JSON.parse(localStorage.getItem(KEEP)); } catch { return null; } };

let live = null;
/** Leaves at once, as if by the door: what the bag holds counts, and so does the bell. */
export function stop() { live?.(); }

export function play(host, opts = {}) {
  stop();
  const old = kept();
  keep(null);
  if (old && old.seed === opts.seed) return Promise.resolve(old.result);
  if (!document.getElementById('pl-heist-css')) {
    const st = document.createElement('style');
    st.id = 'pl-heist-css';
    st.textContent = CSS;
    document.head.append(st);
  }
  const fr = opts.lang === 'fr', w = fr ? T.fr : T.en, still = !!opts.still, s = create(opts);
  const trade = ROOMS[opts.trade] ? opts.trade : 'bar', look = ROOMS[trade];
  const cue = (n) => { try { opts.cue?.(n); } catch { /* sound is a bonus */ } };
  const cash = (part) => { const n = Math.round(((opts.take || 100) * part) / 100).toLocaleString(fr ? 'fr-FR' : 'en-US'); return fr ? `${n}\u00a0$` : `$${n}`; };
  const crew = (opts.crew || []).filter((m) => HELP[m.trait]).slice(0, 3);
  const people = cast({ ...opts, crew }), man = s.who === 'old' ? 'watchman' : people.them;
  const root = document.createElement('div');
  root.className = `pl-heist${still ? ' still' : ''}`;
  root.style.setProperty('--gang', opts.holder?.color || '#6d6a63');
  root.innerHTML = `<div class="pl-heist-top"><div class="pl-heist-sign"><div><b></b><span></span></div></div></div>
    <div class="pl-heist-scene"><canvas role="img"></canvas></div>
    <div class="pl-heist-low"><div class="pl-heist-work idle"><p role="status"></p><div><canvas></canvas></div></div>
      <button type="button" class="pl-heist-door">${DOOR_ICON}<span></span></button><div class="pl-heist-crew"></div></div>`;
  const $ = (q) => root.querySelector(q);
  const scene = $('.pl-heist-scene'), cv = $('.pl-heist-scene canvas'), work = $('.pl-heist-work'), pad = $('.pl-heist-work canvas'), says = $('.pl-heist-work p'), door = $('.pl-heist-door'), crewBox = $('.pl-heist-crew');
  $('.pl-heist-sign b').textContent = opts.name || '';
  $('.pl-heist-sign span').textContent = opts.holder?.name || '';
  cv.setAttribute('aria-label', w.watch[s.who]);
  if (opts.holder?.logo) {
    const im = new Image();
    im.src = /[/.]/.test(opts.holder.logo) ? opts.holder.logo : `/logos/${opts.holder.logo}.svg`;
    im.alt = '';
    im.onerror = () => im.remove();
    $('.pl-heist-sign').prepend(im);
  }
  const mates = crew.map((m, i) => ({ who: people.crew[i], x: 14 + i * 15, goal: 14 + i * 15, pose: 'wait' }));
  crew.forEach((m, i) => {
    const b = document.createElement('button'), tx = document.createElement('span');
    b.type = 'button';
    b.dataset.c = i;
    if (m.face) { const im = document.createElement('i'); im.style.backgroundImage = `url("${/[/.]/.test(m.face) ? m.face : `/cast/${m.face}.webp`}")`; b.append(im); }
    tx.innerHTML = '<b></b><span></span>';
    tx.firstChild.textContent = m.name.split(' ')[0];
    tx.lastChild.textContent = w.tags[HELP[m.trait]];
    b.append(tx);
    crewBox.append(b);
  });
  if (!crew.length) crewBox.remove();
  const its = s.things.map((t, i) => {
    const b = document.createElement('button'), tag = document.createElement('span');
    b.type = 'button';
    b.className = `pl-heist-it${look.things[i][6] ? ' low' : ''}`;
    b.dataset.i = i;
    b.append(tag);
    scene.append(b);
    return { b, tag, shown: '' };
  });
  host.append(root);

  const c = cv.getContext('2d'), g = pad.getContext('2d'), q = pen(g);
  let W = 0, H = 0, K = 1, OX = 0, FY = 0, D = 1, bg = null, glow = null, art = [], PW = 0, PH = 0;
  let raf = 0, last = 0, clock = 0, begun = false, done = false, shake = 0, floats = [], burst = null, cardAt = 0, endAt = 0, used = false, saved = 0, note = null, spoke = '', wentRed = false, hand = null, snoring = false;
  const X = (x) => OX + x * K, Y = (y) => FY + y * K;

  function size() {
    const b = scene.getBoundingClientRect();
    if (!b.width || !b.height) return;
    D = Math.min(2, window.devicePixelRatio || 1);
    W = b.width; H = b.height;
    K = Math.min(W / 360, H / 246, 2.2);
    const low = 24 * K + Math.max(0, H - 246 * K) * 0.32;
    OX = (W - 360 * K) / 2; FY = H - low;
    for (const [v, a, h] of [[cv, W, H], [pad, work.clientWidth, 0]]) if (h) { v.width = Math.round(a * D); v.height = Math.round(h * D); }
    const layer = () => { const v = document.createElement('canvas'); v.width = cv.width; v.height = cv.height; const x = v.getContext('2d'); x.setTransform(D, 0, 0, D, 0, 0); return [v, x]; };
    const [v, x] = layer();
    x.save(); x.translate(OX, FY); x.scale(K, K);
    room(x, trade, look, -OX / K, (W - OX) / K, -FY / K, low / K);
    x.restore();
    night(x, INK, 1);
    bg = v;
    const [v2, x2] = layer();
    night(x2, '#d3261d', 1.5);
    glow = v2;
    art = s.things.map((t) => [sticker(t.name, false, K, D), sticker(t.name, true, K, D)]);
    s.things.forEach((t, i) => {
      const [tw, th] = THINGS[t.name], bw = Math.max(48, tw * K), bh = Math.max(48, th * K), e = its[i].b.style;
      e.width = `${bw}px`; e.height = `${bh}px`;
      e.left = `${Math.max(0, Math.min(W - bw, X(t.x) - bw / 2))}px`; e.top = `${Y(t.y) - th * K / 2 - bh / 2}px`;
    });
    padSize();
    draw();
  }
  function padSize() {
    const b = pad.parentNode.getBoundingClientRect();
    PW = b.width; PH = b.height;
    if (PH < 20) return;
    pad.width = Math.round(PW * D); pad.height = Math.round(PH * D);
    g.setTransform(D, 0, 0, D, 0, 0);
  }
  // Printed dots closing in from the edges: the night, and later the alarm.
  function night(x, ink, wide) {
    const cx = X(196), cy = FY - 96 * K, rx = 196 * K / wide, ry = 128 * K / wide;
    x.fillStyle = ink;
    for (let y = 0, n = 0; y < H + 6; y += 6, n++) for (let i = n % 2 ? 3 : 0; i < W + 6; i += 6) {
      const e = Math.hypot((i - cx) / rx, (y - cy) / ry) - 1;
      if (e <= 0) continue;
      x.beginPath(); x.arc(i, y, Math.min(4.9, e * (wide > 1 ? 4 : 5.4)), 0, 7); x.fill();
    }
  }

  // ── The room, live ──
  function draw() {
    if (!bg) return;
    const st = stage(s), hot = Math.max(0, (s.alarm - 0.42) / 0.58), jolt = still ? 0 : shake;
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.drawImage(bg, 0, 0);
    c.setTransform(D, 0, 0, D, 0, 0);
    c.save();
    c.translate(Math.sin(jolt * 80) * 5 * jolt, Math.cos(jolt * 66) * 3 * jolt);
    c.save(); c.translate(OX, FY); c.scale(K, K);
    const eye = { who: s.who, man, x: look.at[0], y: look.at[1], stage: st, look: s.look, beam: s.beam, calm: s.calm, year: opts.year || 1980 };
    if (s.who === 'camera' && !s.caught) beam(c, eye, s.watched);
    if (s.who === 'camera' || s.who === 'bouncer') watcher(c, eye, clock, still);
    c.restore();
    s.things.forEach((t, i) => { const a = art[i]?.[t.left > 0 ? 0 : 1]; if (a) c.drawImage(a.cv, X(t.x) + a.x * K, Y(t.y) + a.y * K, a.w * K, a.h * K); });
    c.save(); c.translate(OX, FY); c.scale(K, K);
    if (s.who === 'old' || s.who === 'dog') watcher(c, eye, clock, still);
    for (const m of mates) if (!(done && !s.caught)) you(c, { who: m.who, x: m.x, dir: 1, pose: Math.abs(m.goal - m.x) > 2 ? 'walk' : m.pose }, clock, still, true);
    if (!done || s.caught) {
      const j = s.job, t = j && s.things[j.i];
      you(c, { who: people.you, x: s.x, dir: s.dir, bag: s.bag, busy: s.busy > 0, pose: s.caught ? 'up' : s.walking ? 'walk' : t ? (t.y < -70 ? 'high' : 'low') : 'wait' }, clock, still);
    }
    c.restore();
    if (hot > 0) { c.save(); c.setTransform(1, 0, 0, 1, 0, 0); c.globalAlpha = Math.min(1, s.caught ? (still || (clock * 5) % 2 < 1 ? 1 : 0.45) : hot * (still || st < 3 ? 0.9 : 0.72 + 0.28 * Math.sin(clock * 12))); c.drawImage(glow, 0, 0); c.restore(); }
    if (burst) bang();
    for (const f of floats) {
      c.globalAlpha = Math.min(1, f.life * 2.4);
      c.font = '900 22px "Playfair Display",Georgia,serif'; c.textAlign = 'center'; c.lineJoin = 'round'; c.lineWidth = 6; c.strokeStyle = INK;
      const y = Math.max(62, Y(f.y) - f.h * K - 26) - (still ? 0 : (0.9 - f.life) * 34), x = Math.max(44, Math.min(W - 44, X(f.x)));
      c.strokeText(f.text, x, y); c.fillStyle = '#ffd98a'; c.fillText(f.text, x, y); c.globalAlpha = 1;
    }
    fuse(st);
    c.restore();
  }
  // The alarm is a fuse: it burns towards the bell, and the end of it is red.
  function fuse(st) {
    const p = pen(c), x0 = Math.max(16, W / 2 - 290), x1 = Math.min(W - 50, x0 + 540), y = 24, at = x0 + (x1 - x0) * s.alarm, red = x0 + (x1 - x0) * RED_ZONE;
    const wave = (x) => y + Math.sin(x * 0.055) * 3.4;
    const rope = (a, b, width, col, dash) => { if (b <= a) return; c.beginPath(); for (let x = a; x < b; x += 4) c.lineTo(x, wave(x)); c.lineTo(b, wave(b)); c.lineWidth = width; c.strokeStyle = col; c.lineCap = 'round'; c.setLineDash(dash || []); c.stroke(); c.setLineDash([]); };
    rope(x0, x1, 15, INK); rope(x0, at, 3, '#6d665a', [1, 7]);
    rope(at, x1, 9, PAPER); rope(Math.max(at, red), x1, 9, RED); rope(at + 3, x1, 2.4, 'rgba(18,17,16,.45)', [2, 7]);
    const ring = s.caught || s.chase > 0 ? 1 : st > 2 ? 0.45 : 0, a = still ? 0 : Math.sin(clock * 46) * 0.3 * ring;
    p.at(x1 + 17, y, a, () => {
      p.o(0, 0, 17, PAPER, 0); p.o(0, 0, 14.5, ring ? RED : GOLD, 2.6); p.o(0, 0, 5, PAPER, 2.2); p.l(4, INK, 0, 17, 0, 23); p.o(0, 24, 3.4, INK, 0);
    });
    if (ring) for (const k of [-1, 1]) p.a(x1 + 17, y, 21, k > 0 ? -0.7 : 2.44, k > 0 ? 0.7 : 3.84, 3, PAPER);
    // The spark.
    const n = still ? 1 : 0.8 + 0.3 * Math.sin(clock * 31), yy = wave(at);
    if (!s.caught) { c.fillStyle = INK; star(at, yy, 13.5 * n, 6, 9); c.fillStyle = RED; star(at, yy, 11.5 * n, 5, 9); c.fillStyle = '#ffd98a'; star(at, yy, 7 * n, 3, 8); }
  }
  function star(x, y, r, r2, n, turn = clock * (still ? 0 : 4)) { c.beginPath(); for (let i = 0; i < n * 2; i++) { const a = (i * Math.PI) / n + turn, d = i % 2 ? r2 : r; c.lineTo(x + Math.cos(a) * d, y + Math.sin(a) * d); } c.closePath(); c.fill(); }
  function bang() {
    const k = still ? 1 : Math.min(1, (0.75 - burst.life) * 9), x = Math.max(56, Math.min(W - 56, X(burst.x))), y = Math.max(80, Y(burst.y) - 40);
    c.save(); c.translate(x, y); c.scale(k, k); c.rotate(-0.1);
    c.fillStyle = PAPER; star(0, 0, 60, 41, 12, 0.1); c.fillStyle = INK; star(0, 0, 56, 38, 12, 0.1); c.fillStyle = RED; star(0, 0, 51, 34, 12, 0.1);
    c.font = 'italic 900 20px "Libre Franklin",sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.lineWidth = 5; c.strokeStyle = INK; c.lineJoin = 'round'; c.strokeText(burst.word, 0, 1); c.fillStyle = PAPER; c.fillText(burst.word, 0, 1);
    c.restore();
  }

  // ── What the hands do ── a paper card under the thumb, one mechanism at a time
  const hatch = (x, y, wd, h, f) => { g.save(); g.beginPath(); g.rect(x, y, wd, h); g.clip(); g.fillStyle = f; g.fillRect(x, y, wd, h); g.strokeStyle = 'rgba(18,17,16,.55)'; g.lineWidth = 3; g.beginPath(); for (let i = x - h; i < x + wd; i += 8) { g.moveTo(i, y + h); g.lineTo(i + h, y); } g.stroke(); g.restore(); };
  // Where the pulled thing starts, how far it goes, and how big it is drawn.
  function track() { const [tw, th] = THINGS[s.things[s.job.i].name], k = Math.min((PH - 34) / (th + 10), 1.3, 110 / tw), x0 = (tw * k) / 2 + 14; return [x0, PW - 66 - x0, k]; }
  function pips(j, x, y, dir) { for (let i = 0; i < j.n; i++) q.r(x + dir * i * 15 - 5.5, y, 11, 11, i < j.done ? GOLD : '#fff8e4', 0, 2); }
  function hands() {
    const j = s.job;
    if (!j || PH < 20) return;
    g.fillStyle = PAPER; g.fillRect(0, 0, PW, PH);
    const mid = PW / 2, bad = shake > 0.3 && !still ? Math.sin(shake * 70) * 4 : 0;
    g.save(); g.translate(bad, 0);
    if (j.kind === 'tap') {
      const R = Math.min(PW * 0.42, PH - 20), cy = PH - 9, ang = (p) => Math.PI * (1.06 + p * 0.88);
      g.beginPath(); g.arc(mid, cy, R, Math.PI, 0); g.closePath(); g.fillStyle = '#e4d8b8'; g.fill(); g.lineWidth = 3.5; g.strokeStyle = INK; g.stroke();
      g.beginPath(); g.arc(mid, cy, R - 4, ang(j.z - j.w / 2), ang(j.z + j.w / 2)); g.arc(mid, cy, R * 0.52, ang(j.z + j.w / 2), ang(j.z - j.w / 2), true); g.closePath(); g.fillStyle = GOLD; g.fill(); g.lineWidth = 2.6; g.stroke();
      for (let i = 0; i <= 20; i++) { const a = ang(i / 20), l = i % 5 ? 6 : 12; q.l(i % 5 ? 1.6 : 3, INK, mid + Math.cos(a) * (R - 5), cy + Math.sin(a) * (R - 5), mid + Math.cos(a) * (R - 5 - l), cy + Math.sin(a) * (R - 5 - l)); }
      const a = ang(j.p), on = Math.abs(j.p - j.z) <= j.w / 2;
      q.l(9, INK, mid, cy, mid + Math.cos(a) * (R - 12), cy + Math.sin(a) * (R - 12)); q.l(4, on ? PAPER : RED, mid, cy, mid + Math.cos(a) * (R - 12), cy + Math.sin(a) * (R - 12));
      q.o(mid, cy, 13, INK, 0); q.o(mid, cy, 6, GOLD, 0);
    } else if (j.kind === 'hold') {
      const x0 = 18, wd = PW - 36, y = 8, h = 28, zx = x0 + (j.z - j.w / 2) * wd, zw = j.w * wd;
      q.r(x0, y, wd, h, '#e4d8b8', 0, 0); hatch(zx + zw, y, x0 + wd - zx - zw, h, '#e58b82'); q.r(zx, y, zw, h, GOLD, 0, 0);
      q.r(x0, y + 7, Math.max(0, j.f * wd), h - 14, RED, 0, 0); q.r(x0, y, wd, h, null, 0, 3); q.l(3, INK, zx, y, zx, y + h); q.l(3, INK, zx + zw, y, zx + zw, y + h);
      const fx = x0 + j.f * wd; q.p(INK, [fx - 9, y + h + 11, fx + 9, y + h + 11, fx, y + h - 1], 0);
      // The bar in the crack: it opens a little more with each good pull.
      const top = y + h + 15, gap = 7 + (j.done / j.n) * 20 + j.f * 9, bh = PH - top;
      q.r(-6, top, mid + 6 - 40, bh + 9, '#8d949a', 0, 3); q.r(mid - 40 + gap, top, PW, bh + 9, '#a9b0b4', 0, 3); q.r(mid - 40, top, gap, bh + 9, INK, 0, 0);
      for (let i = 0; i < 3; i++) { q.o(16 + i * 34, top + bh / 2, 3.4, '#5d6468', 0); q.o(mid + 40 + i * 40, top + bh / 2, 3.4, '#5d6468', 0); }
      const long = Math.min(PW * 0.42, bh * 1.45);
      q.at(mid - 38 + gap * 0.4, top + bh * 0.82, -0.2 - j.f * 0.34 + (still || !j.on ? 0 : Math.sin(clock * 60) * 0.012 * j.f), () => { q.l(16, INK, -9, 5, 6, 0, long, 0); q.l(10, RED, -9, 5, 6, 0, long, 0); q.l(2.4, 'rgba(255,255,255,.5)', 12, -2.6, long - 6, -2.6); });
    } else if (j.kind === 'dial') {
      const R = Math.min(PH * 0.405, 88), cy = PH - R * 0.98, near = j.near || 0;
      g.lineCap = 'butt';
      for (let i = 0; i < 11; i++) { const a = -Math.PI / 2 + (i - 5) * 0.27, on = near > 0.05 && Math.abs(i - 5) <= near * 5.4; q.o(mid + Math.cos(a) * (R + 13), cy + Math.sin(a) * (R + 13), 5.4, on ? (near > 0.86 ? RED : GOLD) : '#d8cba6', 1.8); }
      q.o(mid, cy, R, INK, 0); q.o(mid, cy, R - 4, '#3f4a42', 0);
      for (let i = 0; i < 40; i++) { const a = ((i * 9 + j.a) * Math.PI) / 180 - Math.PI / 2, l = i % 5 ? 6 : 11; q.l(i % 5 ? 1.7 : 3, PAPER, mid + Math.cos(a) * (R - 7), cy + Math.sin(a) * (R - 7), mid + Math.cos(a) * (R - 7 - l), cy + Math.sin(a) * (R - 7 - l)); if (i % 10 === 0 && R > 60) q.at(mid + Math.cos(a) * (R - 26), cy + Math.sin(a) * (R - 26), a + Math.PI / 2, () => q.t(String(i), 0, 0, 13, PAPER)); }
      q.o(mid, cy, R * 0.42, '#c4cbce', 3); for (let i = 0; i < 6; i++) { const a = (j.a * Math.PI) / 180 + i * 1.047; q.l(3, '#6a6f74', mid + Math.cos(a) * R * 0.26, cy + Math.sin(a) * R * 0.26, mid + Math.cos(a) * R * 0.37, cy + Math.sin(a) * R * 0.37); }
      q.p(RED, [mid - 8, cy - R - 3, mid + 8, cy - R - 3, mid, cy - R + 11], 2.4);
      // Which way round.
      const sx = mid + j.side * (R + 44), dir = j.side; q.a(sx - dir * 26, cy + 4, 30, dir > 0 ? -0.9 : Math.PI - 0.8, dir > 0 ? 0.8 : Math.PI + 0.9, 8, INK);
      const ex = sx - dir * 26 + Math.cos(0.8) * 30 * dir, ey = cy + 4 + Math.sin(0.8) * 30; q.p(INK, [ex - 13 * dir - 2 * dir, ey - 1, ex + 9 * dir, ey - 7, ex - 7 * dir, ey + 15], 0);
    } else {
      const [x0, wd, k] = track(), x1 = x0 + wd, y = PH - 26, x = x0 + j.p * wd;
      q.r(10, y, PW - 20, 14, '#b07a3e', 0, 3); for (const [a, b] of j.rough) { hatch(x0 + a * wd, y, (b - a) * wd, 14, RED); q.r(x0 + a * wd, y, (b - a) * wd, 14, null, 0, 2.4); for (let i = x0 + a * wd + 5; i < x0 + b * wd - 3; i += 10) q.p(INK, [i - 5, y, i, y - 7, i + 5, y], 0); }
      // The bag waits at the end of the shelf.
      q.o(PW - 32, y - 22, 25, '#b8860b', 3); q.r(PW - 47, y - 54, 30, 13, '#b8860b', 3, 3); q.t('$', PW - 32, y - 20, 24, INK);
      const a = art[j.i]?.[0], hot = (j.strain || 0);
      for (let i = 0; i < 3; i++) if (hot < 0.5) { const ax = x + x0 - 4 + i * 13; if (ax < x1 - 6) q.l(4, `rgba(18,17,16,${0.55 - i * 0.14})`, ax, y - 26, ax + 7, y - 19, ax, y - 12); }
      if (a) { const sh = still || hot < 0.6 ? 0 : Math.sin(clock * 60) * Math.min(3, hot * 1.6), full = s.things[j.i].name === 'engine' ? 0 : 1; g.drawImage(a.cv, x + a.x * k + sh, y + a.y * k * full + 1, a.w * k, a.h * k); }
      if (hot > 0.6) for (const sg of [-1, 1]) for (let i = 0; i < 2; i++) q.a(x, y - 24, 40 + i * 9, sg > 0 ? -0.5 : Math.PI - 0.5, sg > 0 ? 0.5 : Math.PI + 0.5, 3.4, hot > 0.95 ? RED : GOLD);
    }
    g.restore();
    if (j.kind === 'hold') pips(j, PW - 26, PH - 24, -1); else pips(j, 18, 8, 1);
  }

  function say(text, tone = '', idle = false, intro = false) {
    const key = tone + idle + (Array.isArray(text) ? text.join('') : text);
    if (key === spoke) return;
    spoke = key;
    const was = work.classList.contains('idle');
    work.className = `pl-heist-work${idle ? ' idle' : ''}${intro ? ' intro' : ''}`;
    says.className = tone;
    says.replaceChildren(...[].concat(text).map((x) => Object.assign(document.createElement('span'), { textContent: x })));
    if (was !== idle || !idle) padSize();
  }
  function hud() {
    const j = s.job, st = stage(s);
    if (done) return;
    if (note && clock > note.till) note = null;
    if (!begun) say(opts.first ? w.intro : [w.watch[s.who] + '.', w.idle], '', true, true);
    else if (s.chase) say(w.run, 'bad', true);
    else if (s.goal === 'door') say(w.home, '', true);
    else if (j) {
      if (note) say(note.text, 'good');
      else if (st > 2) say(w.red, 'bad');
      else if (s.watched) say(w.turn[s.turn], 'bad');
      else if (s.calm && j.done > 0) say(w.turn.snore, 'good');
      else say(w.how[j.kind]);
    } else say(note ? note.text : st > 2 ? w.red : s.bag ? w.more : w.idle, '', true);
    door.classList.toggle('go', st > 2 || !!s.chase);
    root.classList.toggle('bang', !!burst);
    const label = s.bag ? w.out(cash(s.bag)) : w.door, d = door.lastElementChild;
    if (d.textContent !== label) d.textContent = label;
    its.forEach((it, i) => {
      const t = s.things[i], text = cash(t.worth * t.left);
      if (it.shown !== text) { it.shown = it.tag.textContent = text; it.b.setAttribute('aria-label', `${THINGS[t.name][fr ? 4 : 3]}, ${text}`); it.b.disabled = t.left <= 0; }
      it.b.classList.toggle('on', s.goal === i || j?.i === i);
    });
  }

  return new Promise((resolve) => {
    const finish = (r) => {
      if (live !== leaveNow) return;
      live = null;
      keep(null);
      cancelAnimationFrame(raf); ro.disconnect(); off.forEach((f) => f()); root.remove();
      resolve(r);
    };
    const leaveNow = () => finish(begun ? wayOut(s) : null);
    live = leaveNow;
    const off = [], on = (t, e, f, o) => { t.addEventListener(e, f, o); off.push(() => t.removeEventListener(e, f, o)); };
    const save = () => keep({ seed: opts.seed, result: wayOut(s) });
    const begin = () => { if (begun) return; begun = true; save(); };

    function end() {
      done = true;
      save();
      const bad = s.caught || s.bag < 1, e = document.createElement('div');
      e.className = `pl-heist-end${bad ? ' bad' : ''}`;
      e.setAttribute('role', 'status');
      e.innerHTML = '<b></b><span></span>';
      e.firstChild.textContent = s.caught ? w.caught : bad ? w.none : stage(s) > 2 ? w.close : w.clean;
      e.lastChild.textContent = s.caught ? w.lost : bad ? w.nothing : cash(s.bag);
      door.disabled = true;
      its.forEach((it) => (it.b.disabled = true));
      cardAt = clock + (s.caught && !still ? 0.45 : 0.05);
      endAt = cardAt + 1.3;
      floats = [];
      door.classList.remove('go');
      if (s.caught) door.lastElementChild.textContent = w.door;
      say(s.caught ? w.why : w.gone, s.caught ? 'bad' : '', true);
      cue(s.caught ? 'bad' : 'good');
      if (s.caught) shake = 1;
      end.card = e;
    }
    const pick = (i) => { if (done) return; begin(); if (s.things[i]?.left > 0) { go(s, i); cue('tap'); } };
    const leave = () => { if (done) return; begin(); if (s.goal !== 'door') cue('tap'); go(s, 'door'); };
    function call(i) {
      if (used || done || s.chase || !crew[i]) return;
      begin();
      used = true;
      const h = help(s, crew[i].trait), m = mates[i], at = s.job ? s.x - 26 : s.x + 26;
      crewBox.classList.add('used');
      crewBox.children[i].classList.add('in');
      if (h === 'hush') { m.goal = Math.max(80, look.at[0] - 52); m.pose = 'high'; } else if (h === 'push') m.goal = at; else if (h === 'more') m.goal = Math.max(66, at); else if (h === 'shield') m.goal = 58;
      if (h !== 'out') note = { text: `${crew[i].name.split(' ')[0]} ${w.helps[h]}.`, till: clock + 2 };
      cue('crew');
    }

    function tick(now) {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, last ? (now - last) / 1000 : 0);
      last = now;
      if (document.hidden || !dt) return;
      clock += dt;
      shake = Math.max(0, shake - dt * 3.4);
      floats = floats.filter((f) => (f.life -= dt) > 0);
      if (burst && (burst.life -= dt) <= 0) burst = null;
      for (const m of mates) { const d = m.goal - m.x; m.x += Math.sign(d) * Math.min(Math.abs(d), 190 * dt); }
      if (begun && !done) {
        const slips = s.slips, at = s.job ? s.things[s.job.i] : null, was = s.job;
        keysMove(dt);
        // Small, even steps: a slow phone plays the same game.
        for (let left = dt; left > 1e-4 && !s.over; left -= 1 / 60) {
          step(s, Math.min(left, 1 / 60));
          if (s.got) floats.push({ text: `+${cash(s.got.n)}`, x: s.got.x, y: s.got.y, h: s.got.h, life: 0.9 });
          if (s.click) cue(was && !s.job ? 'cash' : 'pick');
        }
        if (s.slips > slips) { shake = 1; burst = { x: at?.x ?? s.x, y: at?.y ?? -40, word: w.noise[s.slips % 2], life: 0.75 }; cue('miss'); }
        if (!s.job) hand = null;
        if (!wentRed && stage(s) > 2) { wentRed = true; cue('threat'); }
        if (s.watched && !snoring) cue('lamp');
        snoring = s.watched;
        if (s.chase && !end.rang) { end.rang = true; cue('bad'); }
        if (clock - saved > 0.6) { saved = clock; save(); }
        if (s.over) end();
      }
      if (done && end.card && clock > cardAt) { scene.append(end.card); end.card = null; }
      if (done && clock > endAt) return finish(result(s));
      hud(); draw(); hands();
    }

    // ── Hands ──
    const spot = (e) => { const b = pad.getBoundingClientRect(); return [e.clientX - b.left, e.clientY - b.top]; };
    const angle = ([x, y]) => { const R = Math.min(PH * 0.405, 88); return (Math.atan2(y - (PH - R * 0.98), x - PW / 2) * 180) / Math.PI; };
    on(work, 'pointerdown', (e) => {
      if (e.button > 0 || done || hand) return;
      e.preventDefault();
      if (!s.job) return;
      begin();
      work.setPointerCapture?.(e.pointerId);
      const at = spot(e);
      hand = { id: e.pointerId, x: at[0], p: s.job.p, a: angle(at), kind: s.job.kind, i: s.job.i };
      press(s);
    });
    on(work, 'pointermove', (e) => {
      if (!hand || e.pointerId !== hand.id || !s.job || s.job.i !== hand.i) return;
      const at = spot(e);
      if (hand.kind === 'slide') pull(s, hand.p + (at[0] - hand.x) / track()[1]);
      if (hand.kind === 'dial') { const a = angle(at); let d = a - hand.a; if (d > 180) d -= 360; if (d < -180) d += 360; hand.a = a; turn(s, d); }
    });
    for (const ev of ['pointerup', 'pointercancel']) on(work, ev, (e) => { if (hand?.id === e.pointerId) { release(s); hand = null; } });
    on(root, 'click', (e) => {
      const b = e.target.closest('button');
      if (!b) return;
      if (b.dataset.i) pick(+b.dataset.i); else if (b.dataset.c) call(+b.dataset.c); else leave();
    });
    // On a keyboard: 1 to 4 to choose, Space to act, the arrows to turn and pull, 0 for the door, 7 to 9 for the crew.
    const keys = new Set();
    function keysMove(dt) {
      if (!keys.size || !s.job) return;
      const d = (keys.has('ArrowRight') ? 1 : 0) - (keys.has('ArrowLeft') ? 1 : 0), fast = keys.has('Shift') ? 0.4 : 1;
      if (s.job.kind === 'dial') turn(s, d * 105 * fast * dt);
      if (s.job.kind === 'slide' && d > 0) pull(s, s.job.p + ((0.22 * fast * (isRough(s.job) ? 0.4 : 1)) / s.things[s.job.i].heavy) * dt);
    }
    on(window, 'keydown', (e) => {
      if (done || e.key === 'Escape' || e.key === 'Tab') return;
      if (/^[1-4]$/.test(e.key)) pick(+e.key - 1);
      else if (e.key === '0' || e.key === 'Backspace') leave();
      else if (/^[7-9]$/.test(e.key)) call(+e.key - 7);
      else if (e.key.startsWith('Arrow') || e.key === 'Shift') keys.add(e.key);
      else if ((e.key === ' ' || e.key === 'Enter') && s.job) { if (!e.repeat) press(s); } else return;
      e.preventDefault();
    });
    on(window, 'keyup', (e) => { keys.delete(e.key); if ((e.key === ' ' || e.key === 'Enter') && !hand) { release(s); if (s.job) e.preventDefault(); } });
    on(window, 'blur', () => { keys.clear(); release(s); hand = null; });
    on(document, 'visibilitychange', () => { last = 0; if (document.hidden && begun && !done) save(); });
    const ro = new ResizeObserver(size);
    ro.observe(scene);
    ready([people.you, ...people.crew, ...(s.who === 'old' || s.who === 'bouncer' ? [man] : [])]);
    size(); hud();
    raf = requestAnimationFrame(tick);
  });
}
