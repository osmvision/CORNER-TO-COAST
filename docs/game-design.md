# Corner to Coast: game design

## Pillars

1. **Corner to coast.** Corner → Block → District → City → State → Region → National. Each rung opens new systems: politics at City, interstate routes at Region, the Bureau at National.
2. **Everything is written down.** The **Ledger** records debts, favors, grudges and witnesses. A consequence can come due weeks or years later. Characters remember what you did.
3. **The world keeps moving.** Hourly ticks, AI powers act, other players act. Lieutenants follow standing orders while you're offline.
4. **Crime has a cost.** Heat, prison, betrayal, what your neighborhood thinks of you. The game shows what the life does to people.

## Gameplay loop

- **Screen:** the zoomable map (country → city → district → your block), a side panel (you, crew, cash, heat), the Situations inbox, the Ledger, the paper.
- **A session (10–20 min, a few times a day):** read the paper → answer waiting Situations → spend Hustle on instant actions → give orders that resolve on the next tick → set standing orders before logging off.
- **The game changes as you rise:** street-level choices at the Corner, then managing a crew, then lieutenants and politics in a city, then routes and wars between cities, then the Bureau and the Book at the national level.
- **Fights** aren't action scenes: you pick an approach (quiet, loud, negotiate), and crew strength, weapons, intel and surprise decide the result. A turf war pushes on a district over several ticks.
- **No game over:** arrest means you play from prison; death means you play as your heir.

## Systems

- **Stats:** dirty and clean cash, Respect, Fear, Heat (per district), Community standing (per district), crew Loyalty.
- **Map:** 50 states → about 40 launch cities → 8–20 districts per city (generated from a seed) → blocks. Interstates are routes. Ports and border crossings are where goods come in.
- **Rackets** unlock by era: dice games, numbers, protection, loansharking, fencing, chop shops, bootleg tapes, gambling dens, and moving product on the interstates. Fronts (laundromat, car wash, record store, nightclub) turn dirty cash into clean.
- **Crew:** characters with traits (some hidden, such as *snitch-prone*), loyalty and ambition. Lieutenants run districts, and an ambitious one can split off and found a rival power.
- **The Law:** the heat ladder, plus a hidden **Case** meter fed by informants, wiretaps and seized books. Bought cops and judges let you see the Case or slow it down. Prison means fewer actions, but you can still run things from inside.
- **Politics** (from the City rung): aldermen, mayors, judges. Elections every 4 in-game years, and a crackdown candidate can win.
- **Situations:** dilemmas written as data files (RON). Each one has trigger conditions (rung, place, era, heat, Ledger entries), 2–4 choices, and immediate or delayed effects. New stories need no new code.

## Shared world and pacing

- One world on one server, ticking every real hour. One real day is one in-game week.
- Hustle points regenerate for instant actions. Big operations resolve on the tick.
- Players found or join crews (boss, lieutenants, soldiers), form alliances, go to war, trade Book pages and put out hits. They can also snitch on each other to the Law, and anyone the street catches snitching is marked.
- **Under the radar:** new players are protected for their first in-game weeks, and players far above them can't target them.
- The AI powers keep the map full when few players are online.

## Coming back

Reasons to play one more turn, never punishment for staying away: no real money, nothing earned ever decays, no fake timers.

- **Rep and titles:** every action and choice earns rep. Twelve titles from Lookout to Kingpin (`data/titles.ron`), each with a lasting perk (more hustle, cheaper recruits, bigger collections…) and a full hustle refill.
- **Jobs board:** three short goals built from the player's state ("Make the rounds 3 times", "Stack $650"), each worth cash and rep, sometimes doubled. A finished job is replaced at once (`data/jobs.ron`).
- **Daily shift:** once per real day, cash and a hustle refill that grow for seven days in a row. One missed day keeps the streak. Day seven can turn up a page.
- **The Black Book:** twelve pages in four sets (`data/book.ron`), dropped by dice, corners, situations and the shift, never twice. Every miss makes the next page likelier. A full set grants a perk.
- **While you were away:** a recap of what changed since the last visit.
- **Leaderboards:** rep, cash and corners, nationally or per city.

## Look: Newsprint Noir

The whole UI is a 1980s newspaper: paper, black ink, bold condensed headlines, serif body text. Red is kept for heat, blood and danger. Situations look like clipped articles. The Daily Ledger is a true front page. The full visual system lives in `DESIGN.md` (repo root).

## Must-haves for later

From the first playtest of the mockup:

- **A 3D, much more interactive map:** states raised by how strongly they're held, a camera that flies down from the country to a city and its districts, things happening on the map (raids, wars, shipments on the interstates). Likely built with WebGL (three.js through JS interop, or a Rust WebGL crate).
- **More contrast and punch:** the page must not look faded. Deeper blacks, brighter paper, bolder red.
- **Characters:** portraits for bosses, crew, cops and NPCs.
- **Personalization:** customize your character (look, name, nickname, style) and your crew.
- **Gang logos:** a logo for each of the sixteen powers, and player crews design their own.

## Roadmap

0. Skeleton: story, design, workspace, map page, world tick. **(now)**
1. Accounts (Supabase Auth) and the First Night.
2. The Ledger and Situations engine, plus the first 30 situations.
3. Districts, rackets, crew, heat.
4. Crews between players, wars, the Daily Ledger.
5. AI powers acting on the tick, eras.
6. Deploy (Render, always-on) and a closed playtest.

The must-haves above slot into phases 1–3: character creation and portraits in 1, logos with the powers, the 3D map as soon as districts exist.
