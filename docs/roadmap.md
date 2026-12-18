# Roadmap: from prototype to production

## Done

- Rust engine with 43 tests, Leptos SSR + hydration, Axum server
- Supabase Postgres persistence with catch-up of missed ticks on restart
- Security layer: CSP and security headers, per-IP rate limit, 16 KB body limit, input checks, 50,000 player cap
- Brotli/gzip compression and cache headers for static assets
- CI: format, clippy (server and WebAssembly), tests, release build, security smoke test
- Security CI: weekly `cargo audit`, gitleaks secret scan, Dependabot
- Docker image and Render blueprint, `/healthz`

## Next: before opening to the public

1. **Real accounts.** Today a player is a random id in the browser's localStorage: clearing the browser loses the character, and anyone holding the id can play it. Move to Supabase Auth (email + Google/Discord), verify JWTs on the server with the project's JWKS, and link one player per account.
2. **Database schema.** The world is saved as one JSON row every tick. Split it into tables (players, cities, powers, ledger entries, events) so saves are incremental, history is queryable, and a bad save can't wipe everything.
3. **Backups.** Turn on Supabase daily backups and keep a weekly dump outside Supabase.
4. **Observability.** Structured logs (`tracing` JSON), an error tracker, and an uptime check on `/healthz`.
5. **Load test.** k6 or `oha` against the server functions: target 500 concurrent players on one instance, measure tick time and save time.

## Later: scaling

- Paid always-on instance (Render Starter or a small VPS) so the world never sleeps
- Move per-request world reads off the global lock (snapshot per tick)
- CDN for `/vendor`, `/pkg` and art
- End-to-end browser tests (Playwright) in CI
- Admin tools: reset world, ban player, edit content live

## Operations checklist

- Rotate the Supabase database password and secret key that were shared during setup, then update `DATABASE_URL` in `.env` and in Render.
- Keep secrets only in `.env` (never committed), Render environment variables and GitHub Actions secrets.
