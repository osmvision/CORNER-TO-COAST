// Recruit: three people on the stoop, one question between them, then you pick who to trust.
// The page never knows who is lying. The only clue is in the words of the answer.
// play(host, opts) -> { pick: 0..2 | null, asked: 'who' | 'why' | 'money' | null }, or null if closed before asking.

const T = {
  en: {
    title: 'Three want in', first: 'You get one question. Then pick who to trust.', rest: 'One question. One pick.',
    tap: 'Tap someone to step up.', ask: 'Ask {name} one question', used: 'That was your question. Trust the words?',
    who: 'Who sent you?', why: 'Why now?', money: 'And the money?',
    hire: 'Hire {name}', hire0: 'Hire', none: 'Nobody', hired: 'Hired', gone: 'You send them home.',
    Careful: 'Careful', Driver: 'Driver', Muscle: 'Muscle', Hothead: 'Hothead', Smart: 'Smart', Loyal: 'Loyal', Greedy: 'Greedy',
  },
  fr: {
    title: 'Trois candidats', first: 'Une seule question. Puis choisis à qui faire confiance.', rest: 'Une question. Un choix.',
    tap: 'Touche quelqu’un pour l’appeler.', ask: 'Une question pour {name}', used: 'C’était ta question. Tu y crois ?',
    who: 'Qui t’envoie ?', why: 'Pourquoi maintenant ?', money: 'Et l’argent ?',
    hire: 'Prendre {name}', hire0: 'Prendre', none: 'Personne', hired: 'Dans l’équipe', gone: 'Tu renvoies tout le monde.',
    Careful: 'Prudence', Driver: 'Au volant', Muscle: 'Gros bras', Hothead: 'Tête brûlée', Smart: 'Tête pensante', Loyal: 'Loyauté', Greedy: 'Appât du gain',
  },
};
const ASKS = ['who', 'why', 'money'];

const CSS = `
.pl-recruit-g{position:absolute;inset:0;overflow:hidden;display:grid;grid-template-rows:auto minmax(0,1fr) auto;background:#3b332d;color:var(--ink,#121110);font-family:var(--body,Georgia,serif);touch-action:manipulation;user-select:none;-webkit-user-select:none;padding:env(safe-area-inset-top,0) 0 env(safe-area-inset-bottom,0)}
.pl-recruit-g *{box-sizing:border-box}
.pl-recruit-top{padding:10px 150px 10px 16px;min-height:68px;background:var(--ink,#121110);color:var(--paper,#f6f1e3);display:grid;align-content:center;gap:3px}
.pl-recruit-top h2{margin:0;font:italic 900 24px/1.05 var(--display,Georgia,serif);color:inherit;text-wrap:balance}
.pl-recruit-top p{margin:0;font-size:15px;line-height:1.25}
.pl-recruit-people{display:grid;grid-template-rows:repeat(3,minmax(0,1fr));min-height:0;background:repeating-linear-gradient(0deg,#0003 0 2px,#0000 2px 26px),repeating-linear-gradient(90deg,#0002 0 2px,#0000 2px 58px),#4a4038}
.pl-recruit-p{position:relative;display:grid;grid-template-columns:36% minmax(0,1fr);align-items:center;min-height:0;min-width:0;margin:0;padding:0 12px 0 0;border:0;border-bottom:7px solid #211c18;border-radius:0;background:none;color:inherit;font:inherit;letter-spacing:0;text-transform:none;text-align:left;cursor:pointer;overflow:hidden;animation:pl-recruit-in .34s var(--snap,cubic-bezier(.2,1.3,.4,1)) both;animation-delay:calc(var(--i)*110ms)}
@keyframes pl-recruit-in{from{transform:translateX(-46px);opacity:0}}
.pl-recruit-face{align-self:end;justify-self:center;height:100%;width:100%;min-height:0;display:flex;align-items:flex-end;justify-content:center;transition:transform .26s var(--snap,cubic-bezier(.2,1.3,.4,1)),filter .2s;transform-origin:50% 100%}
.pl-recruit-face img{height:96%;width:100%;object-fit:contain;object-position:50% 100%;filter:drop-shadow(0 0 0 #f6f1e3) drop-shadow(4px 0 0 #0006);pointer-events:none}
.pl-recruit-say{position:relative;justify-self:stretch;margin-left:10px;padding:8px 12px 10px;background:var(--paper,#f6f1e3);border:2.5px solid var(--ink,#121110);box-shadow:4px 4px 0 var(--ink,#121110);transition:transform .22s var(--snap,cubic-bezier(.2,1.3,.4,1)),background .2s}
.pl-recruit-say::before{content:"";position:absolute;left:-11px;top:50%;width:17px;height:17px;background:inherit;border:solid var(--ink,#121110);border-width:0 0 2.5px 2.5px;transform:translateY(-50%) rotate(45deg)}
.pl-recruit-who{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 8px;margin-bottom:2px}
.pl-recruit-who b{font:900 18px/1.15 var(--display,Georgia,serif)}
.pl-recruit-who i{font:800 14px/1.15 var(--label,sans-serif);color:var(--red-text,#9e1711)}
.pl-recruit-txt{display:block;font-size:16px;line-height:1.25;text-wrap:pretty}
.pl-recruit-txt u{text-decoration:none;display:inline-block;animation:pl-recruit-word .16s ease-out both}
@keyframes pl-recruit-word{from{opacity:0;transform:translateY(6px)}}
.pl-recruit-p.on .pl-recruit-face{transform:translateX(5px) scale(1.09)}
.pl-recruit-p.on .pl-recruit-face img{filter:drop-shadow(3px 0 0 #f6f1e3) drop-shadow(-3px 0 0 #f6f1e3) drop-shadow(0 -3px 0 #f6f1e3) drop-shadow(6px 0 0 var(--red,#c8201a))}
.pl-recruit-some .pl-recruit-p:not(.on) .pl-recruit-face{filter:brightness(.5)}
.pl-recruit-some .pl-recruit-p:not(.on) .pl-recruit-say{background:#cfc5ac}
.pl-recruit-p.told .pl-recruit-say{border-color:var(--red,#c8201a);box-shadow:4px 4px 0 var(--red,#c8201a)}
.pl-recruit-p.told .pl-recruit-txt{font-weight:600}
.pl-recruit-p.told .pl-recruit-say{animation:pl-recruit-pop .26s var(--snap,cubic-bezier(.2,1.3,.4,1))}
@keyframes pl-recruit-pop{from{transform:scale(.8) rotate(-3deg)}}
.pl-recruit-p:focus-visible,.pl-recruit-bot button:focus-visible{outline:4px solid var(--gold,#b8860b);outline-offset:-4px}
.pl-recruit-p.home{transition:transform .38s ease-in,opacity .38s;transition-delay:calc(var(--i)*70ms);transform:translateX(-105%);opacity:.2}
.pl-recruit-bot{padding:10px 16px 14px;background:var(--paper,#f6f1e3);border-top:3px solid var(--ink,#121110);display:grid;gap:10px}
.pl-recruit-q{height:78px;display:grid;grid-template-rows:auto 1fr;gap:6px;align-items:center}
.pl-recruit-q p{margin:0;font:800 15px/1.2 var(--label,sans-serif)}
.pl-recruit-q p:only-child{grid-row:1/3;font:italic 700 20px/1.2 var(--display,Georgia,serif);text-align:center;text-wrap:balance}
.pl-recruit-chips{display:grid;grid-template-columns:repeat(3,1fr);gap:8px;height:100%}
.pl-recruit-bot button{min-height:52px;min-width:48px;margin:0;padding:4px 6px;border:2.5px solid var(--ink,#121110);border-radius:0;background:#fffdf5;color:var(--ink,#121110);font:800 15px/1.15 var(--label,sans-serif);letter-spacing:0;text-transform:none;box-shadow:3px 3px 0 var(--ink,#121110);cursor:pointer;touch-action:manipulation}
.pl-recruit-bot button:active{transform:translate(3px,3px);box-shadow:none}
.pl-recruit-chips button{animation:pl-recruit-chip .24s var(--snap,cubic-bezier(.2,1.3,.4,1)) both}
.pl-recruit-chips button:nth-child(2){animation-delay:50ms}.pl-recruit-chips button:nth-child(3){animation-delay:100ms}
@keyframes pl-recruit-chip{from{transform:translateY(16px) rotate(-3deg);opacity:0}}
.pl-recruit-row{display:grid;grid-template-columns:1fr 2fr;gap:10px}
.pl-recruit-bot .go{background:var(--red,#c8201a);color:#fff;font-size:17px}
.pl-recruit-bot .go small{display:block;font-size:14px;font-weight:700}
.pl-recruit-bot button:disabled{background:#d9cfb6;color:#5a5346;box-shadow:none;cursor:default}
.pl-recruit-deal{position:absolute;inset:0;z-index:5;display:grid;place-items:center;background:#120f0de0;animation:pl-recruit-dim .14s both}
@keyframes pl-recruit-dim{from{opacity:0}}
.pl-recruit-card{position:relative;width:min(250px,64vw,46vh);padding:10px 10px 12px;background:var(--paper,#f6f1e3);border:3px solid var(--ink,#121110);box-shadow:9px 9px 0 var(--red,#c8201a);text-align:center;animation:pl-recruit-slap .3s cubic-bezier(.5,0,.9,.6) .4s both}
@keyframes pl-recruit-slap{from{transform:translateY(-34vh) scale(1.9) rotate(16deg);opacity:0}30%{opacity:1}to{transform:rotate(-4deg)}}
.pl-recruit-card div{aspect-ratio:1.05;background:#8f8264;border:2.5px solid var(--ink,#121110);display:flex;align-items:flex-end;justify-content:center;overflow:hidden}
.pl-recruit-card img{width:92%;display:block}
.pl-recruit-card b{display:block;margin-top:8px;font:900 27px/1.05 var(--display,Georgia,serif)}
.pl-recruit-card i{font:800 15px/1.2 var(--label,sans-serif);color:var(--red-text,#9e1711)}
.pl-recruit-card strong{position:absolute;right:-20px;top:12px;padding:5px 12px;background:var(--red,#c8201a);color:#fff;border:3px solid var(--ink,#121110);font:italic 900 22px/1.1 var(--display,Georgia,serif);animation:pl-recruit-stamp .16s ease-in .74s both}
@keyframes pl-recruit-stamp{from{transform:scale(2.4) rotate(14deg);opacity:0}to{transform:rotate(7deg)}}
.pl-recruit-deal svg{position:absolute;left:50%;top:50%;width:min(420px,96vw);transform:translate(-50%,-50%);overflow:visible;animation:pl-recruit-off .16s ease-in .5s both}
@keyframes pl-recruit-off{to{opacity:0}}
.pl-recruit-l{animation:pl-recruit-hl .4s cubic-bezier(.3,0,.3,1) both}
.pl-recruit-r{animation:pl-recruit-hr .4s cubic-bezier(.3,0,.3,1) both}
@keyframes pl-recruit-hl{0%{transform:translateX(-190px)}45%{transform:none}62%{transform:translateY(-13px)}82%{transform:translateY(9px)}}
@keyframes pl-recruit-hr{0%{transform:translateX(190px)}45%{transform:none}62%{transform:translateY(-13px)}82%{transform:translateY(9px)}}
.pl-recruit-still *{animation:none!important;transition:none!important}
.pl-recruit-still svg{display:none}
.pl-recruit-still .pl-recruit-card{transform:rotate(-2deg)}
@media (max-height:700px) and (orientation:portrait){.pl-recruit-top{min-height:62px;padding-block:6px}.pl-recruit-top h2{font-size:21px}.pl-recruit-top p{font-size:14px}.pl-recruit-txt{font-size:15px;line-height:1.2}.pl-recruit-say{padding:5px 10px 7px}.pl-recruit-bot{padding:8px 14px 12px;gap:8px}.pl-recruit-q{height:74px}.pl-recruit-bot .pl-recruit-chips button{font-size:14px;padding-inline:2px}}
@media (orientation:landscape){
.pl-recruit-people{grid-template-rows:minmax(0,1fr);grid-template-columns:repeat(3,minmax(0,1fr))}
.pl-recruit-p{grid-template-columns:minmax(0,1fr);grid-template-rows:auto minmax(0,1fr);gap:18px;padding:22px 16px 0;border-bottom-width:12px}
.pl-recruit-face{grid-row:2}
.pl-recruit-say{grid-row:1;margin:0;justify-self:center;width:100%;max-width:370px}
.pl-recruit-say::before{left:50%;top:auto;bottom:-11px;border-width:0 2.5px 2.5px 0;transform:translateX(-50%) rotate(45deg)}
.pl-recruit-txt{font-size:19px;line-height:1.3}.pl-recruit-who b{font-size:22px}
.pl-recruit-p.on .pl-recruit-face{transform:scale(1.05)}
.pl-recruit-bot{grid-template-columns:minmax(0,1.5fr) minmax(0,1fr);align-items:end;gap:20px;padding-inline:max(16px,calc(50vw - 520px))}
}
@media (orientation:landscape) and (max-height:480px){
.pl-recruit-top{min-height:60px;padding-block:2px}.pl-recruit-top h2{font-size:20px}.pl-recruit-top p{font-size:14px;line-height:1.1}
.pl-recruit-p{padding:6px 8px 0;gap:8px;border-bottom-width:5px}
.pl-recruit-txt{font-size:14px;line-height:1.18}.pl-recruit-who b{font-size:16px}.pl-recruit-say{padding:3px 8px 5px}
.pl-recruit-bot{padding-block:5px 8px}.pl-recruit-q{height:70px;gap:3px}
.pl-recruit-card{width:min(190px,44vh)}
}`;

const HANDS = `<svg viewBox="0 0 420 170" aria-hidden="true" stroke="#121110" stroke-width="5" stroke-linejoin="round" stroke-linecap="round">
<g class="pl-recruit-r"><path d="M440 30 300 46v82l140 22z" fill="#6b2a22"/><path d="M304 42l-22 3v86l22 3z" fill="#f6f1e3"/><path d="M284 50q-40-10-72 4l-44 22q-10 9 2 16l28 2 10 26q34 16 76 6z" fill="#b98562"/></g>
<g class="pl-recruit-l"><path d="M-20 30 120 46v82L-20 150z" fill="#1e2b2a"/><path d="M116 42l22 3v86l-22 3z" fill="#f6f1e3"/><path d="M136 50q38-12 62 0l42 20q14 10 4 20-8 6-20 0l-26-10" fill="#dcae8a"/><path d="M136 126q22 12 46 8l54-2q12-3 10-12 12-2 9-13 8-6 1-14l-58-13-34 4-28-20z" fill="#dcae8a"/><path d="M246 120l-42-4M255 107l-46-7" fill="none"/></g>
<path d="M210 26V2M172 34 158 14M248 34l14-20" stroke="#f6f1e3" stroke-width="7" fill="none"/></svg>`;

let live = null;
export function stop() { live?.(); }

export function play(host, opts = {}) {
  stop();
  return new Promise((resolve) => {
    const { lang = 'en', still = false, first = false, people = [], hire = 0, cue, speed = 1 } = opts;
    const t = T[lang] || T.en;
    const say = (k, name) => t[k].replace('{name}', name);
    const esc = (x) => String(x ?? '').replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
    const loc = (x) => (typeof x === 'string' ? x : x?.[lang] ?? x?.en ?? '');
    const cash = (n) => (lang === 'fr' ? `${n} $` : `$${n}`);
    const sound = (n) => { try { cue?.(n); } catch { /* sound is a bonus */ } };
    const face = (p) => `<img src="${esc(p.face || '/cast/p-daniel.webp')}" alt="" draggable="false">`;
    if (!document.getElementById('pl-recruit-css')) document.head.append(Object.assign(document.createElement('style'), { id: 'pl-recruit-css', textContent: CSS }));

    const g = Object.assign(document.createElement('div'), {
      className: `pl-recruit-g${still ? ' pl-recruit-still' : ''}`,
      innerHTML: `<header class="pl-recruit-top"><h2>${t.title}</h2><p>${first ? t.first : t.rest}</p></header>
      <div class="pl-recruit-people">${people.map((p, i) => `<button type="button" class="pl-recruit-p" style="--i:${i}" data-i="${i}" aria-pressed="false"><span class="pl-recruit-face">${face(p)}</span><span class="pl-recruit-say"><span class="pl-recruit-who"><b>${esc(p.name)}</b><i>${esc(t[p.trait] || p.trait)}</i></span><span class="pl-recruit-txt">${esc(loc(p.claim))}</span></span></button>`).join('')}</div>
      <footer class="pl-recruit-bot"><div class="pl-recruit-q"></div><div class="pl-recruit-row"><button type="button" data-none>${t.none}</button><button type="button" class="go" data-hire disabled></button></div></footer>
      <p role="status" style="position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)"></p>`,
    });
    host.append(g);
    const $ = (s) => g.querySelector(s);
    const folk = [...g.querySelectorAll('.pl-recruit-p')], q = $('.pl-recruit-q'), go = $('[data-hire]');
    let on = null, asked = null, over = null, dead = false;

    const end = () => {
      if (dead) return;
      dead = true; live = null;
      clearTimeout(timer); clearTimeout(fuse);
      window.removeEventListener('keydown', key, true);
      g.remove();
      // A question already asked is spent, even if the player walks off.
      resolve(over || (asked ? { pick: null, asked } : null));
    };
    let timer = 0, fuse = 0;
    live = end;

    const paint = () => {
      const p = people[on];
      folk.forEach((b, i) => { b.classList.toggle('on', i === on); b.setAttribute('aria-pressed', i === on); });
      $('.pl-recruit-people').classList.toggle('pl-recruit-some', on !== null);
      go.disabled = !p;
      go.innerHTML = `${p ? esc(say('hire', p.name)) : t.hire0}${hire ? `<small>${cash(hire)}</small>` : ''}`;
      q.innerHTML = asked ? `<p>${t.used}</p>` : !p ? `<p>${t.tap}</p>`
        : `<p>${esc(say('ask', p.name))}</p><div class="pl-recruit-chips">${ASKS.map((k) => `<button type="button" data-ask="${k}">${t[k]}</button>`).join('')}</div>`;
    };
    const choose = (i) => {
      if (over || i === on || !people[i]) return;
      on = i; sound('tap'); paint();
    };
    const ask = (k) => {
      if (over || asked || on === null) return;
      asked = k; sound('page');
      const txt = loc(people[on].answers[k]), b = folk[on];
      b.classList.add('told');
      b.querySelector('.pl-recruit-txt').innerHTML = still ? esc(txt) : txt.split(' ').map((w, i) => `<u style="animation-delay:${120 + i * 45}ms">${esc(w)}</u>`).join(' ');
      $('[role=status]').textContent = `${people[on].name}: ${txt}`;
      paint();
      // The chips are gone: keep a keyboard player inside the game.
      if (g.contains(document.activeElement) || document.activeElement === document.body) go.focus({ preventScroll: true });
    };
    const finish = (pick) => {
      if (over) return;
      over = { pick, asked };
      g.querySelectorAll('button').forEach((b) => (b.disabled = true));
      const p = people[pick];
      if (p) {
        const d = Object.assign(document.createElement('div'), { className: 'pl-recruit-deal', innerHTML: `${HANDS}<div class="pl-recruit-card"><div>${face(p)}</div><b>${esc(p.name)}</b><i>${esc(t[p.trait] || p.trait)}</i><strong>${t.hired}</strong></div>` });
        g.append(d);
        fuse = setTimeout(() => sound('stamp'), 700 / speed);
      } else { folk.forEach((b) => b.classList.add('home')); q.innerHTML = `<p>${t.gone}</p>`; }
      $('[role=status]').textContent = p ? `${t.hired}: ${p.name}` : t.gone;
      timer = setTimeout(end, (p ? 1180 : still ? 700 : 620) / speed);
    };

    g.addEventListener('click', (e) => {
      const b = e.target.closest('button');
      if (!b || b.disabled) return;
      if (b.dataset.i) choose(+b.dataset.i);
      else if (b.dataset.ask) ask(b.dataset.ask);
      else if ('none' in b.dataset) finish(null);
      else if ('hire' in b.dataset) finish(on);
    });
    const key = (e) => {
      if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); end(); return; }
      if (e.repeat && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); return; }
      const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
      const i = '123'.includes(e.key) ? +e.key - 1 : step ? (on === null ? (step > 0 ? 0 : 2) : (on + step + 3) % 3) : -1;
      if (i < 0 || !folk[i]) return;
      e.preventDefault(); e.stopPropagation();
      folk[i].focus({ preventScroll: true }); choose(i);
    };
    window.addEventListener('keydown', key, true);
    paint();
  });
}
