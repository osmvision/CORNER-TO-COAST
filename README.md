<div align="center">

# Corner to Coast

**One corner. One crew. The whole map.**

A bilingual, browser-based strategy game set in a fictional American underworld, starting on New Year's Eve 1979.

### [▶ Play it in your browser](https://osmvision.github.io/corner-to-coast/)

Free, on phone or computer, in English or French. The first load can take up to a minute.

[![CI](https://github.com/osmvision/CORNER-TO-COAST/actions/workflows/ci.yml/badge.svg)](https://github.com/osmvision/CORNER-TO-COAST/actions/workflows/ci.yml)
[![Security](https://github.com/osmvision/CORNER-TO-COAST/actions/workflows/security.yml/badge.svg)](https://github.com/osmvision/CORNER-TO-COAST/actions/workflows/security.yml)
[![License: MIT](https://img.shields.io/badge/code-MIT-black.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-2024-b7410e?logo=rust)
![Leptos](https://img.shields.io/badge/Leptos-0.8-ef3939)

![The table map: every city flies its gang's colours](docs/images/map.png)

</div>

> **Status:** active prototype. Systems are still being built and the world may be reset.

## Screenshots

| Dive into a city | Inside scenes |
| --- | --- |
| ![A night city diorama with gang districts](docs/images/city.png) | ![The precinct scene with Officer Brody](docs/images/scene.png) |

| Choose your edition | On a phone |
| --- | --- |
| ![The edition picker over the faction map](docs/images/edition-picker.png) | <img src="docs/images/phone.png" alt="The stoop scene on a phone" width="220"> |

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

## Deploy

The repository ships a `Dockerfile` and a Render blueprint (`render.yaml`). On [Render](https://render.com), choose **New → Blueprint**, pick this repository, and enter `DATABASE_URL` (the Supabase *Session pooler* string) when asked. The health check is `/healthz`.

## Security

Every response carries strict security headers, requests are rate-limited per IP and capped at 16 KB, and CI runs `cargo audit`, a secret scan and a security smoke test (`scripts/security-smoke.sh`) on every push. Please report vulnerabilities privately; see [SECURITY.md](SECURITY.md).

## Roadmap

See [docs/roadmap.md](docs/roadmap.md).

## Contributing

Bug reports, ideas and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, and follow the [code of conduct](CODE_OF_CONDUCT.md).

## License

- **Code** is under the [MIT License](LICENSE).
- **Story, characters, gang names and game text** (`data/`, `docs/story.md`, and the in-game writing) are © osmvision, all rights reserved.
- **Third-party assets** keep their own licences: character art in `public/cast/` ([LICENSE](public/cast/LICENSE.txt)), three.js in `public/vendor/three/` ([LICENSE](public/vendor/three/LICENSE)), and US map shapes from public-domain Census data via us-atlas.
