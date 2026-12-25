// The first question a new player gets, asked before the game itself has arrived: on a phone that is
// several seconds of black screen turned into something to tap. Same words and look as `LangPick` in
// cutin.rs, which takes over if the game wakes up before the answer.
(() => {
  const KEY = 'ctc_lang';
  try { if (localStorage.getItem(KEY)) return; } catch { return; }
  if (location.pathname !== '/' || document.querySelector('.langpick')) return;
  const french = (navigator.language || '').toLowerCase().startsWith('fr');
  const paper = (lang, n, name, line, kicker) => `<button type="button" class="edition${french === (lang === 'fr') ? ' suggested' : ''}" data-lang="${lang}">
    <span class="edition-key">${n}</span><span class="edition-kicker">${kicker}</span><span class="edition-mast">The Daily Ledger</span>
    <span class="edition-name">${name}</span><span class="edition-line">${line}</span></button>`;
  const box = document.createElement('div');
  box.className = 'langpick first';
  box.setAttribute('role', 'dialog');
  box.setAttribute('aria-modal', 'true');
  box.setAttribute('aria-label', 'Language · Langue');
  box.innerHTML = `<h1>Pick your edition <span>Choisis ton édition</span></h1><div class="editions">${
    paper('en', 1, 'English edition', 'Read the streets in English.', 'Extra! Extra!')}${
    paper('fr', 2, 'Édition française', 'Lis la rue en français.', 'Édition spéciale !')}</div>
    <p class="langpick-note">You can switch later · Tu pourras changer plus tard</p>`;

  let done = false;
  const leave = () => { removeEventListener('keydown', keys); game.disconnect(); box.remove(); };
  const pick = (lang) => {
    if (done) return;
    done = true;
    localStorage.setItem(KEY, lang);
    document.documentElement.lang = lang;
    for (const e of box.querySelectorAll('.edition')) e.classList.add(e.dataset.lang === lang ? 'chosen' : 'dropped');
    setTimeout(leave, 420);
  };
  const keys = (e) => { const lang = { 1: 'en', e: 'en', 2: 'fr', f: 'fr' }[e.key.toLowerCase()]; if (lang) pick(lang); };
  box.addEventListener('click', (e) => { const b = e.target.closest('.edition'); if (b) pick(b.dataset.lang); });
  addEventListener('keydown', keys);
  // The game is awake and asks by itself: it stands where this one stood, without coming in again.
  const game = new MutationObserver(() => {
    if (done || !document.querySelector('.langpick:not(.first)')) return;
    document.documentElement.classList.add('first-asked');
    leave();
  });
  document.body.append(box);
  game.observe(document.body, { childList: true, subtree: true });
})();
