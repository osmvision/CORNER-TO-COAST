# Contributing to Corner to Coast

Thanks for helping. This guide covers what you need to make a useful change.

## Before you start

- **Bugs:** open an issue with the bug template. Say what you did, what you expected and what happened, plus your browser and device.
- **Ideas:** open an issue with the feature template before writing code, so we can agree on the design first. The game's direction is set in [docs/game-design.md](docs/game-design.md) and [DESIGN.md](DESIGN.md).
- **Security problems:** never in a public issue. See [SECURITY.md](SECURITY.md).

## Set up

```sh
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cp .env.example .env    # optional: the game runs in memory without a database
cargo leptos watch
```

Open <http://127.0.0.1:3000>. Set `TICK_SECONDS=5` to watch the world move quickly.

## Where things live

| Change | Place |
| --- | --- |
| Game rules, the tick, players | `crates/engine` (pure Rust, no I/O) |
| Story content: situations, jobs, titles, the Book | `data/*.ron` |
| Screens, translations | `crates/app/src`, `crates/app/src/i18n.rs` |
| 3D map and city dive | `public/js/map.js`, `public/js/` (`crates/app/js/map3d.js` is only its front) |
| Server, persistence, security layers | `crates/server` |
| Look and feel | `style/main.scss`, following [DESIGN.md](DESIGN.md) |

## Rules for a pull request

1. One change per pull request, with a clear title.
2. Every player-facing string goes through `i18n.rs` in **English and French**.
3. Rules changes come with tests in `crates/engine`.
4. Screenshots or a short clip for any visible change, on a computer and a phone.
5. Run the same checks as CI before pushing:

```sh
cargo fmt --all
cargo clippy -p engine -p server --all-targets -- -D warnings
cargo clippy -p frontend --target wasm32-unknown-unknown -- -D warnings
cargo test -p engine
```

6. Never commit `.env`, keys or connection strings. CI scans every push for secrets.

## Content guidelines

The world is fictional: invented gangs, bosses and events in real US cities. Keep it that way. No real people, no real criminal organisations, and no content that glorifies harm to real groups. The game shows what the life costs.

## Licence

Code you contribute is released under the [MIT License](LICENSE). By contributing story text or art you agree it may be used in the game under the terms in the README.
