// The screen an energy action is played on. It loads the game's own script the first time that
// game is needed, gives it an empty full-screen element, and hands back what happened.
//
// It always ends: a script that is missing or breaks says 'failed' and the action runs on Auto,
// and the close button works whatever the game is doing. Nothing is spent before the first touch;
// after it, leaving means giving up: a second tap confirms, the energy goes, and nothing is won.

// Next to this file in the build: the same sound engine the page uses, silent while sound is off.
import { count, cue, lose, setGame, suspense, win } from './sound.js';

const FILES = { dice: 'dice', corner: 'corner', collect: 'collect', recruit: 'recruit', hide: 'hide', heist: 'heist', watch: 'watch', haggle: 'haggle', talk: 'talk' };
/** What giving up means. The dice, the recruits and the robbery say it themselves when they are stopped. */
const FOLD = { corner: { outcome: 'backed' }, collect: { bags: 0 }, hide: { seen: 3 }, talk: { outcome: 'backed' } };
const LOAD = 9000; // milliseconds before a script that does not come is given up on
const T = {
  en: { auto: 'Auto', autoHint: 'Auto: skip the game this time', close: 'Close', leave: 'Give up?', leaveHint: 'Give up: the energy is spent and you win nothing' },
  fr: { auto: 'Auto', autoHint: 'Auto : passer le jeu cette fois', close: 'Fermer', leave: 'Abandonner ?', leaveHint: 'Abandonner : l’énergie est dépensée et tu ne gagnes rien' },
};

// The payoff you can see. Loaded with the first game; without it, the game is the same.
let juice = null;
const juiced = () => import('/js/juice.js').then((m) => { juice = m; }).catch(() => {});
const burst = (o) => { if (juice) juice.burst(o); else juiced().then(() => juice?.burst(o)); };

/** How well it went, by game: 'small', 'good', 'huge', 'lost', or nothing worth a sound. */
function verdict(game, r) {
  if (r.outcome) return r.outcome === 'won' ? (r.edge > 2 ? 'huge' : 'good') : r.outcome === 'lost' ? 'lost' : '';
  switch (game) {
    case 'collect': return r.bags > 4 && !r.caught ? 'huge' : r.bags > 2 ? 'good' : r.bags ? 'small' : r.caught ? 'lost' : '';
    case 'hide': return r.seen > 2 ? 'lost' : r.seen ? 'small' : 'good';
    case 'heist': return r.caught ? 'lost' : r.bag >= 130 ? 'huge' : r.bag >= 60 ? 'good' : r.bag ? 'small' : '';
    case 'watch': return r.found > 2 ? 'good' : r.found ? 'small' : '';
    case 'recruit': return r.pick === null || r.pick === undefined ? '' : 'small';
    default: return ''; // the dice pay out on their own
  }
}

const store = (go) => { try { return go(localStorage); } catch { return null; } };
export const playMode = () => (store((s) => s.getItem('ctc_play')) === 'auto' ? 'auto' : 'play');
export const setPlayMode = (mode) => { store((s) => s.setItem('ctc_play', mode)); };

const load = (game) => import(`/js/play/${FILES[game]}.js`);
/** Starts fetching a game's script while the server deals it. */
export const playWarm = (game) => { if (FILES[game]) { load(game).catch(() => {}); juiced(); } };

/**
 * Something good or bad arrived on the main screen: money, a corner, a rank, respect. One call, one
 * sound and one burst, whatever came in together. Money flies to the money counter.
 */
export function payoff(kind, amount, lang) {
  const big = { city: 'huge', rank: 'huge', corner: 'good' }[kind];
  if (kind === 'cash') count(Math.min(900, 420 + amount / 4), { bell: amount >= 50 }); else cue(kind);
  const size = big || (kind === 'cash' && (amount >= 1000 ? 'good' : amount >= 50 ? 'small' : ''));
  if (!size) return;
  const print = (n) => (lang === 'fr' ? `+${n.toLocaleString('fr-FR')}\u00a0$` : `+$${n.toLocaleString('en-US')}`);
  burst({ size, print, amount: kind === 'cash' ? amount : 0, to: kind === 'cash' ? '.res-cash' : null });
}

let live = null;
export const playClose = () => live?.settle('closed');

/** Plays the game described by `json`. Resolves to 'auto', 'closed', 'failed' or the result as JSON. */
export function playOpen(json) {
  playClose();
  const opts = JSON.parse(json), t = T[opts.lang] || T.en;
  const home = document.querySelector('.game') || document.body;
  opts.still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  // A game that says 'won' or 'lost' itself has had its moment; the others get it when they end.
  let told = '';
  opts.cue = (kind, o) => {
    if (['won', 'lost'].includes(kind) || (opts.game === 'heist' && ['good', 'bad'].includes(kind))) {
      told = kind;
      if (kind === 'won') { win('good'); return burst({ size: 'good', still: opts.still }); }
      if (kind === 'good') return win('small');
    }
    return cue(kind, o);
  };
  opts.sfx = { count, win, lose, suspense };
  opts.juice = burst;
  juiced();
  setGame(true);
  opts.first = !store((s) => s.getItem(`ctc_played_${opts.game}`));

  return new Promise((resolve) => {
    const root = document.createElement('div');
    root.className = 'play';
    root.setAttribute('role', 'dialog');
    root.setAttribute('aria-modal', 'true');
    root.setAttribute('aria-label', opts.title || opts.game);
    root.innerHTML = `<div class="play-stage" data-focus tabindex="-1"></div>
      <div class="play-top"><button type="button" class="play-auto">${t.auto}</button><button type="button" class="play-x"><span aria-hidden="true">\u00d7</span></button></div>`;
    const stage = root.firstElementChild, auto = root.querySelector('.play-auto'), x = root.querySelector('.play-x');
    auto.setAttribute('aria-label', t.autoHint);
    x.setAttribute('aria-label', t.close);
    let module = null, touched = false, sure = 0;

    const settle = (what) => {
      if (live !== me) return;
      live = null;
      clearTimeout(sure);
      window.removeEventListener('keydown', key, true);
      root.remove();
      setGame(false);
      try { module?.stop?.(); } catch { /* it is gone from the page already */ }
      if (typeof what === 'object') {
        const how = told || what === FOLD[opts.game] ? '' : verdict(opts.game, what);
        if (how === 'lost') lose(); else if (how) { win(how); burst({ size: how, still: opts.still }); }
        store((s) => s.setItem(`ctc_played_${opts.game}`, '1'));
        what = JSON.stringify({ ...what, seed: opts.seed });
      }
      resolve(what);
    };
    const me = { settle };
    live = me;

    const leave = () => {
      if (!touched) return settle('closed');
      if (!FOLD[opts.game]) {
        // Its answer comes through the promise below; one that does not answer is closed anyway.
        setTimeout(() => settle('closed'), 120);
        return module.stop();
      }
      if (sure) return settle(FOLD[opts.game]);
      x.firstElementChild.textContent = t.leave;
      x.setAttribute('aria-label', t.leaveHint);
      x.classList.add('sure');
      sure = setTimeout(() => {
        sure = 0;
        x.classList.remove('sure');
        x.firstElementChild.textContent = '\u00d7';
        x.setAttribute('aria-label', t.close);
      }, 3500);
    };
    const touch = () => {
      if (touched || !module) return;
      touched = true;
      auto.hidden = true;
    };
    // Before every listener of the page and of the game: Escape is this screen's, and so are the
    // keys pressed on its own two buttons.
    function key(e) {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopImmediatePropagation();
        if (!e.repeat) leave();
      } else if (e.target.closest?.('.play-top')) {
        e.stopImmediatePropagation();
      } else if (e.key !== 'Tab' && !e.ctrlKey && !e.metaKey && !e.altKey) {
        touch();
      }
    }
    window.addEventListener('keydown', key, true);
    stage.addEventListener('pointerdown', touch, true);
    x.addEventListener('click', leave);
    auto.addEventListener('click', () => settle('auto'));
    home.append(root);

    const late = new Promise((_, no) => setTimeout(() => no(new Error('too slow')), LOAD));
    Promise.race([load(opts.game), late])
      .then((m) => {
        if (live !== me) return null;
        module = m;
        return m.play(stage, opts);
      })
      .then((result) => settle(result && typeof result === 'object' ? result : 'closed'))
      .catch((e) => {
        if (live === me) console.warn('game', opts.game, e);
        settle('failed');
      });
  });
}
