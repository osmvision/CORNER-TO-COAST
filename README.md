# Corner to Coast

**The Daily Ledger** is a bilingual, browser based strategy game set in a fictional American underworld beginning in 1980. Start with one corner, build a crew, and make choices that can follow you for years.

> **Development status:** active prototype. The game and its systems are still being built; there is no public demo yet. This screenshot is from the current local build.

## Screenshot

The opening edition picker sits over the live faction map. Choose English or French to begin.

![The edition picker over the faction map](docs/images/edition-picker.png)

## The game

Corner to Coast pairs a zoomable 3D map of the United States with a newspaper inspired game interface. Choose a city, take over an empty corner, and work your way through a world shared with rival powers. The story is fictional; only the cities and states are real.

The current prototype includes:

- An interactive US map with faction territories, cities, and city level views.
- English and French editions.
- Character creation and an opening story with consequential choices.
- A simulated world with rival factions, turns, and a newspaper style news feed.
- A Rust game engine and a Leptos web interface rendered on the server and hydrated in the browser.

The broader story and design plans are in [the story bible](docs/story.md) and [game design](docs/game-design.md). The visual direction is documented in [DESIGN.md](DESIGN.md), and the current product scope is in [PRODUCT.md](PRODUCT.md).

## Run locally

### Requirements

- Rust stable and Cargo
- The `wasm32-unknown-unknown` Rust target
- [`cargo-leptos`](https://github.com/leptos-rs/cargo-leptos)
- A browser with WebGL support for the 3D map

Install the WebAssembly target and Leptos runner if needed:

```sh
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
```

From the repository root, start the development server:

```sh
cargo leptos watch
```

Open <http://127.0.0.1:3000>.

The server can run without a database; in that mode the world is kept in memory and resets when the server restarts. To use PostgreSQL persistence, set `DATABASE_URL` to a PostgreSQL connection string and apply the SQL migrations in `migrations/`. `TICK_SECONDS` controls the world tick interval; it defaults to one hour. For a faster local tick, set `TICK_SECONDS=5` in the environment before starting the server.

## Technology

- **Game rules:** Rust (`crates/engine`)
- **Web app:** Leptos with server side rendering and WebAssembly hydration (`crates/app`, `crates/frontend`)
- **HTTP server:** Axum (`crates/server`)
- **Persistence:** PostgreSQL via SQLx; optional for local play
- **3D map:** Three.js, served from `public/vendor/`
- **Game content:** RON data files in `data/`

## Repository map

| Path | Purpose |
| --- | --- |
| `crates/engine` | Game state, rules, progression, and world simulation |
| `crates/app` | Game UI, translations, and map integration |
| `crates/frontend` | Browser hydration entry point |
| `crates/server` | Axum server, ticking, and persistence |
| `data` | Factions, cities, situations, jobs, titles, and other game content |
| `migrations` | PostgreSQL schema migrations |
| `docs` | Story bible, game design, and screenshots |
| `style` | Newsprint Noir styles |

## Contributing

Bug reports and focused proposals are welcome through [GitHub Issues](https://github.com/osmvision/CORNER-TO-COAST/issues). Please include steps to reproduce bugs and note whether they affect the map, game rules, or presentation. Pull requests should explain the player facing change and include screenshots for visible UI changes when practical.

## License

No reuse license has been published yet. Unless a file states otherwise, all rights are reserved by the repository owner; please ask before redistributing or reusing the code or art.
