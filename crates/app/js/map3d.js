// The front of the 3D map. The map itself and three.js behind it (public/js/map.js) come on their own,
// so the page wakes up, shows the paper and answers the first tap without waiting for them. What the
// page says in the meantime is kept in order and told to the map when it arrives.
let map = null;
let waiting = [];

const call = (name, args) => (map ? map[name](...args) : void waiting.push([name, args]));

/** Always answers yes: a map that cannot start says so later, as `onPick('lost', 'yes')`. */
export function mount(container, states, cities, onPick, onHover) {
  import('/js/map.js').then((it) => {
    if (!it.mount(container, states, cities, onPick, onHover)) throw new Error('the map could not start');
    map = it;
    const said = waiting;
    waiting = [];
    for (const [name, args] of said) map[name](...args);
  }).catch((e) => {
    console.warn(e);
    waiting = [];
    onPick('lost', 'yes');
  });
  return true;
}

export const update = (...a) => call('update', a);
export const setPlayer = (...a) => call('setPlayer', a);
export const flyToCity = (...a) => call('flyToCity', a);
export const pulse = (...a) => call('pulse', a);
export const enterCity = (...a) => call('enterCity', a);
export const leaveCity = (...a) => call('leaveCity', a);
export const setEnterLabel = (...a) => call('setEnterLabel', a);
export const setPlaces = (...a) => call('setPlaces', a);
export const setTruck = (...a) => call('setTruck', a);
export const headline = (...a) => call('headline', a);
export const setMode = (...a) => call('setMode', a);
export const setWorld = (...a) => call('setWorld', a);
export const leaveWorld = (...a) => call('leaveWorld', a);
export const selectCountry = (...a) => call('selectCountry', a);
export const hold = (...a) => call('hold', a);
export const setHome = (...a) => call('setHome', a);
export const myStreets = (...a) => call('myStreets', a);
export const zoomMap = (...a) => call('zoomMap', a);
export const cornerNews = (...a) => call('cornerNews', a);
export const openUp = (...a) => call('openUp', a);
