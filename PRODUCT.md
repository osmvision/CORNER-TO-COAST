# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Rust end to end: `engine` crate for the game rules, Leptos (SSR + hydration) for the UI, Axum server, Supabase Postgres through sqlx, Supabase Auth. Hosting later on Render (always-on).

## Users

Public players, from launch, on phone and computer browsers. They check in a few times a day for 10–20 minutes: read what happened, answer choices, give orders, log off. Most check-ins happen on a phone; longer planning sessions happen on a computer.

## Product Purpose

Corner to Coast (working title) is an endless, online, shared-world strategy game. Every player starts as a nobody on one block of a fictional 1980s American underworld and tries to rise to control the whole US map, against sixteen AI gangs and the other players. Success: players come back every day because their choices keep coming back to them.

## Positioning

Every choice is written in a Ledger and can come due weeks or years later, in a world that keeps moving while you're away: hourly ticks, AI gangs, other players, an in-game calendar that walks from 1980 onward. The player's rise changes the game itself, from street-level choices to grand strategy over the whole country.

## Operating Context

Short, frequent sessions: a weekly in-game newspaper (the Daily Ledger), Situations to answer, Hustle points to spend, orders that resolve on the next tick, standing orders for when the player is offline.

## Capabilities and Constraints

- One persistent world on one server. One real hour is one tick; one real day is one in-game week.
- Languages: English and French from the start. Every player-facing text must be translatable, including story content and Situations.
- Must work well on phones and computers.
- Game rules run on the server, never trusted to the browser.
- Planned, not built yet: a 3D, highly interactive map; character portraits; player customization; logos for every gang.

## Brand Commitments

- 1980s–90s setting, crime drama tone. All gangs, bosses and events are fictional; only cities and states are real.
- The game shows the cost of the life (heat, prison, betrayal, neighborhoods); it does not glorify it.
- Chosen visual direction: Newsprint Noir (a 1980s newspaper). The user asked for more contrast and punch than the first mockup, which felt faded.
- "Die Hard" is a film franchise name: not usable as the public title.

## Evidence on Hand

- Story bible: `docs/story.md`. Game design: `docs/game-design.md`.
- No art, portraits, logos or screenshots yet. Do not invent players, reviews or numbers.

## Product Principles

1. Every choice leaves a mark: consequences are delayed, remembered and visible.
2. The world never waits: something has changed every time you come back.
3. Readable first: lots of text and choices, so the hierarchy must stay clear on a phone.
4. Crime has a cost: show it.

## Accessibility & Inclusion

Bilingual (EN/FR). Text-heavy game: body text must stay readable on small screens, and color must never be the only way to tell gangs apart on the map.
