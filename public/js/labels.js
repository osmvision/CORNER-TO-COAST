// Who may write where on the map. Every name, tag and counter asks for a place on screen, the most
// important first; one that would cover another moves aside, or steps back until there is room.

const PAD = 2;
/** How long a name must have room before it (re)appears: nothing flickers while the map moves. */
const DWELL = 260;

export function makePlacer() {
  // Rectangles taken this round, four numbers each. The array only grows, so a frame allocates nothing.
  let taken = new Float32Array(4 * 256);
  let count = 0;

  function free(x0, y0, x1, y1) {
    for (let i = 0; i < count; i += 4) {
      if (x0 < taken[i + 2] && x1 > taken[i] && y0 < taken[i + 3] && y1 > taken[i + 1]) return false;
    }
    return true;
  }

  function block(x0, y0, x1, y1) {
    if (count + 4 > taken.length) {
      const more = new Float32Array(taken.length * 2);
      more.set(taken);
      taken = more;
    }
    taken[count] = x0; taken[count + 1] = y0; taken[count + 2] = x1; taken[count + 3] = y1;
    count += 4;
  }

  /**
   * Finds a place for `it` ({w, h} in px) among `at`, an array of [x, y] centres in order of taste.
   * It keeps the place it had while that one is free. Returns the index, or -1.
   */
  function place(it, at, n = at.length) {
    const w = it.w / 2 + PAD;
    const h = it.h / 2 + PAD;
    let pick = -1;
    if (it.at >= 0 && it.at < n) {
      const [x, y] = at[it.at];
      if (free(x - w + PAD, y - h + PAD, x + w - PAD, y + h - PAD)) pick = it.at;
    }
    for (let k = 0; pick < 0 && k < n; k++) {
      if (free(at[k][0] - w, at[k][1] - h, at[k][0] + w, at[k][1] + h)) pick = k;
    }
    if (pick >= 0) block(at[pick][0] - w + PAD, at[pick][1] - h + PAD, at[pick][0] + w - PAD, at[pick][1] + h - PAD);
    return pick;
  }

  /**
   * Whether `it` may be seen now that it was given place `k`: gone at once when it has none, back
   * (or somewhere else) only once the place has held for a moment. Its room stays reserved meanwhile.
   */
  function settle(it, k, now, dwell = DWELL) {
    if (k < 0) { it.at = -1; it.since = 0; it.on = false; return false; }
    if (k !== it.at) {
      it.on = false;
      it.at = k;
      it.since = now;
    }
    if (!it.on && now - it.since >= (it.seen ? dwell : 0)) { it.on = true; it.seen = true; }
    return it.on;
  }

  return { start() { count = 0; }, block, free, place, settle };
}

/** On a phone nothing written on the map goes under 12px. After the page's own styles. */
const TYPE = `
@media (max-width: 760px), (max-height: 500px) {
  .map-label, .map-label.big { font-size: 12px; }
  .map-label.mine { font-size: 13px; }
  .place-pin span, .corner-pin span { font-size: 12px; }
  .mode-money .corner-pin span[data-take]:not([data-take=""])::after { font-size: 12px; }
  .mode-money .corner-pin.holder-you span[data-take]:not([data-take=""]) { font-size: 12px; }
  .world-name { font-size: 12px; letter-spacing: 0.08em; }
  .world-name.rank-1, .world-name.rank-2 { font-size: 13px; letter-spacing: 0.12em; }
  .world-tag span, .world-hover { font-size: 12px; }
}`;

export function mapType() {
  const el = document.createElement('style');
  el.textContent = TYPE;
  document.head.appendChild(el);
}
