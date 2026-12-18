# Design: Newsprint Noir

The game is a 1980s newspaper that is also a war map. The page is paper and ink, and the map is the one object on it that feels physical: a raised, tilted relief of the country that you can press, turn and zoom. Light theme, because a newspaper is read in daylight and on phones anywhere.

## Color

| Token | Value | Use |
|---|---|---|
| `--paper` | `#f6f1e3` | page |
| `--paper-shade` | `#e9e0c8` | clippings, hover fills |
| `--ink` | `#121110` | text, rules, map slab |
| `--ink-2` | `#3d3a35` | secondary text (≥ 7:1 on paper) |
| `--red` | `#c8201a` | heat, danger, the player's pins, live tick |
| `--red-text` | `#9e1711` | red used as text on paper |

Rules: black is truly black and paper is bright; no grey wash over the page. Red appears only for heat, danger, the player and the tick. Never as decoration.

**Power inks** (map fills and power marks). Every power also has a print pattern so color is never the only cue:

| Power | Ink | Pattern |
|---|---|---|
| The Table | `#1f2a44` | solid |
| Harbor Kings | `#2f6f8f` | lines |
| Commonwealth Crew | `#6b7f3a` | dots |
| Iron Saints | `#55585c` | cross |
| Lakeshore Outfit | `#8a3324` | solid |
| Coral Club | `#e0675c` | lines |
| The Second Line | `#6e4a8c` | dots |
| Southern Crown | `#d4a22a` | solid |
| Hollow Kin | `#9a8550` | cross |
| Lone Star Combine | `#c0612a` | dots |
| The Desert Room | `#e2b878` | lines |
| Sunset Sets | `#c2457a` | cross |
| Fog Harbor | `#8aa3b3` | dots |
| Timberline | `#2e5e45` | lines |
| Iron Horse MC | `#3b2b22` | cross |
| Gateway Syndicate | `#4a7d74` | solid |

## Type

Self-hosted in `public/fonts/`.

| Role | Face | Notes |
|---|---|---|
| Masthead | UnifrakturMaguntia | the paper's name only |
| Headlines | Playfair Display 900 / 700 | tight leading (1.02–1.1), tracking ≥ -0.02em |
| Body | Source Serif 4 | 17px on phones, 18px on desktop, measure ≤ 70ch |
| Labels, numbers, buttons | Libre Franklin 600–800 | uppercase with 0.08em tracking for section names, tabular numerals for cash and dates |
| Ledger entries | Special Elite | only for typed Ledger lines, never for UI |

## Composition

- **Front page grid.** Desktop: masthead → dateline → headline → map (two thirds) beside the player's column (file, Situation). Below: three news columns. Phone: compact masthead, map full width, then file, Situation, news, one column.
- **Rules, not cards.** Sections are separated by thin and double rules, the way a paper is. No rounded boxes, no card grids, no shadows on panels.
- **The clipping.** A Situation is a cut-out from the paper: dashed cut edge, paper-shade fill, a slight tilt. It's the only tilted panel.
- **Section names** sit in the rule line itself (Libre Franklin, uppercase), never as a label floating above a heading.

## The map

- A relief slab: the nation outline stacked several times in ink below the states gives it thickness, and the whole map tilts back in perspective.
- States are filled with their power's ink and pattern. On hover a state lifts and casts a soft shadow; on click the camera zooms to that state and shows its cities.
- Cities are paper dots with ink rings; the player's corner is a red pin.
- The hover card names the state, its power and the boss. On touch, tap shows the card and a second tap zooms.
- Later: true 3D (WebGL), heights by strength, a camera that flies to districts, events on the map.

## Motion

One authored moment: **the tick**. When the week turns, the dateline is re-stamped (the new date presses in with a short ink-bleed) and any state that changed hands flashes red once. Everything else is quiet: hover lift is 150ms ease-out, zoom is 600ms exponential ease-out. Respect `prefers-reduced-motion` (no tilt animation, instant zoom).

## Controls and states

- Buttons are ink-bordered rectangles; hover inverts to ink on paper; focus is a 2px ink outline offset 2px; disabled is ink-2 at 50% with no hover.
- Text selection is red on paper. Links underline with a 3px offset.
- Loading: the map slab shows without fills, with a line saying the presses are running. Errors say what failed and what to try, in the paper's voice.

## Language

Every visible string comes from a translation table (EN/FR). Dates follow the locale: "Week 1 · Tuesday, January 1, 1980" / "Semaine 1 · mardi 1 janvier 1980".
