// Keyboard and screen-reader behaviour shared by every dialog and radio group, whichever component
// draws it: the top dialog takes the focus, what is behind it goes inert, and closing it gives the
// focus back.

const DIALOG = '[aria-modal="true"]';
let top = null;
let opener = null;
let frozen = [];

function layer(el) {
  let z = 0;
  for (let e = el; e && !e.classList.contains('game'); e = e.parentElement) {
    z = Math.max(z, Number(getComputedStyle(e).zIndex) || 0);
  }
  return z;
}

function thaw() {
  frozen.forEach((e) => (e.inert = false));
  frozen = [];
}

function freezeBehind(el) {
  for (let e = el; e.parentElement && !e.classList.contains('game'); e = e.parentElement) {
    for (const other of e.parentElement.children) {
      // Messages stay readable over a dialog, and a sheet's backdrop still closes it.
      if (other === e || other.inert || other.matches('[aria-live], .callout, .sheet-scrim')) continue;
      other.inert = true;
      frozen.push(other);
    }
  }
}

function sync() {
  const next = [...document.querySelectorAll(DIALOG)]
    .map((el) => [layer(el), el])
    .reduce((a, b) => (a && a[0] > b[0] ? a : b), null)?.[1] ?? null;
  const changed = next !== top;
  if (changed && !top) opener = document.activeElement;
  thaw();
  top = next;
  if (!top) {
    if (changed && opener?.isConnected) opener.focus({ preventScroll: true });
    return;
  }
  freezeBehind(top);
  if (changed && !top.contains(document.activeElement)) {
    const target = top.querySelector('[data-focus], h1, h2') ?? top;
    if (target.tabIndex < 0) target.tabIndex = -1;
    target.focus({ preventScroll: true });
  }
}

let queued = false;
new MutationObserver((changes) => {
  // Counters and map labels change all the time; only elements coming or going matter here.
  const moved = changes.some((c) =>
    [...c.addedNodes, ...c.removedNodes].some((n) => n.nodeType === 1),
  );
  if (queued || !moved) return;
  queued = true;
  requestAnimationFrame(() => {
    queued = false;
    if (top || document.querySelector(DIALOG)) sync();
  });
}).observe(document.body, { childList: true, subtree: true });

window.addEventListener(
  'keydown',
  (e) => {
    // A scene waiting underneath must not hear the keys meant for what covers it.
    const buried = top && !top.matches('.stage') && document.querySelector('.stage');
    if (buried && /^([1-9 ]|Enter)$/.test(e.key)) e.stopPropagation();

    const radio = e.target.closest?.('[role="radio"]');
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!radio || !step) return;
    const all = [...radio.closest('[role="radiogroup"]').querySelectorAll('[role="radio"]')];
    const next = all[(all.indexOf(radio) + step + all.length) % all.length];
    e.preventDefault();
    next.click();
    next.focus();
  },
  true,
);

// Another tab moved to a different life: this one would play its moves in the wrong story.
window.addEventListener('storage', (e) => {
  if (e.key === 'ctc_life') location.reload();
});
