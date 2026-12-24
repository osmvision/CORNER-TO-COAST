// The screen an energy action is played on. It loads the game's own script the first time that
// game is needed, gives it an empty full-screen element, and hands back what happened.
//
// It always ends: a script that is missing or breaks says 'failed' and the action runs on Auto,
// and the close button works whatever the game is doing. Nothing is spent before the first touch;
// after it, leaving means giving up: a second tap confirms, the energy goes, and nothing is won.

// Next to this file in the build: the same sound engine the page uses, silent while sound is off.
import { cue } from './sound.js';

const FILES = { dice: 'dice', corner: 'corner', collect: 'collect', recruit: 'recruit', hide: 'hide', heist: 'heist', watch: 'watch', haggle: 'haggle', talk: 'talk' };
/** What giving up means. The dice, the recruits and the robbery say it themselves when they are stopped. */
const FOLD = { corner: { outcome: 'backed' }, collect: { bags: 0 }, hide: { seen: 3 }, watch: { found: 0 }, haggle: { outcome: 'backed' }, talk: { outcome: 'backed' } };
const LOAD = 9000; // milliseconds before a script that does not come is given up on
const T = {
  en: { auto: 'Auto', autoHint: 'Auto: skip the game this time', close: 'Close', leave: 'Give up?', leaveHint: 'Give up: the energy is spent and you win nothing' },
  fr: { auto: 'Auto', autoHint: 'Auto : passer le jeu cette fois', close: 'Fermer', leave: 'Abandonner ?', leaveHint: 'Abandonner : l’énergie est dépensée et tu ne gagnes rien' },
};

const store = (go) => { try { return go(localStorage); } catch { return null; } };
export const playMode = () => (store((s) => s.getItem('ctc_play')) === 'auto' ? 'auto' : 'play');
export const setPlayMode = (mode) => { store((s) => s.setItem('ctc_play', mode)); };

const load = (game) => import(`/js/play/${FILES[game]}.js`);
/** Starts fetching a game's script while the server deals it. */
export const playWarm = (game) => { if (FILES[game]) load(game).catch(() => {}); };

let live = null;
export const playClose = () => live?.settle('closed');

/** Plays the game described by `json`. Resolves to 'auto', 'closed', 'failed' or the result as JSON. */
export function playOpen(json) {
  playClose();
  const opts = JSON.parse(json), t = T[opts.lang] || T.en;
  const home = document.querySelector('.game') || document.body;
  opts.still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  opts.cue = cue;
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
      try { module?.stop?.(); } catch { /* it is gone from the page already */ }
      if (typeof what === 'object') {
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
