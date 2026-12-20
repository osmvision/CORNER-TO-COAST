//! The resource strip under the masthead: what the player has, always in sight, the way a
//! strategy map keeps its resources along the top. Cash, pressure, respect, standing in the
//! neighbourhood, corners, energy and nights in reserve.
//!
//! Phone first: one row of compact cells, a symbol and a number each; the word stays for screen
//! readers and comes back on wider screens.

use leptos::prelude::*;

use crate::PlayerView;
use crate::cutin::Ticker;
use crate::i18n::{Key, Lang, t};

#[component]
pub fn ResourceBar(me: RwSignal<Option<PlayerView>>, lang: RwSignal<Lang>) -> impl IntoView {
    let get = move |f: fn(&PlayerView) -> i64| {
        Signal::derive(move || me.with(|m| m.as_ref().map_or(0, f)))
    };
    let cash = get(|v| v.player.cash);
    let heat = get(|v| v.player.heat.into());
    let respect = get(|v| v.player.respect.into());
    let standing = get(|v| v.player.standing.into());
    let corners = get(|v| v.player.corners.into());
    let hustle = get(|v| v.player.hustle.into());
    let hustle_max = get(|v| v.player.hustle_max().into());
    let nights = get(|v| v.player.nights.into());
    let prev_heat = StoredValue::new(heat.get_untracked());
    let word = move |k: Key| t(lang.get(), k);

    view! {
        <dl class="resbar" aria-label=move || lang.get().of("Your resources", "Tes ressources")>
            <div class="res res-cash">
                <dt><span>{move || word(Key::Cash)}</span></dt>
                <dd><Ticker value=cash money=true/></dd>
            </div>
            {move || {
                let h = heat.get();
                let from = prev_heat.get_value();
                prev_heat.set_value(h);
                view! {
                    <div class="res res-heat" class:hot={h >= 60} class:rising={h > from}>
                        <dt><i aria-hidden="true">"▲"</i><span>{move || word(Key::Heat)}</span></dt>
                        <dd>
                            <b>{h}</b>
                            <span class="res-bar" aria-hidden="true"><span style=format!("--from: {from}%; --to: {h}%")></span></span>
                        </dd>
                    </div>
                }
            }}
            <div class="res">
                <dt><i aria-hidden="true">"★"</i><span>{move || word(Key::Respect)}</span></dt>
                <dd><Ticker value=respect/></dd>
            </div>
            <div class="res">
                <dt><i aria-hidden="true">"⌂"</i><span>{move || word(Key::Standing)}</span></dt>
                <dd><Ticker value=standing/></dd>
            </div>
            <div class="res">
                <dt><i aria-hidden="true">"⚑"</i><span>{move || word(Key::Corners)}</span></dt>
                <dd><Ticker value=corners/></dd>
            </div>
            <div class="res res-energy" class:empty=move || hustle.get() == 0>
                <dt><i aria-hidden="true">"⚡"</i><span>{move || word(Key::Hustle)}</span></dt>
                <dd>{move || format!("{}/{}", hustle.get(), hustle_max.get())}</dd>
            </div>
            <div class="res res-nights">
                <dt><i aria-hidden="true">"☾"</i><span>{move || lang.get().of("Nights", "Nuits")}</span></dt>
                <dd>{move || format!("{}/{}", nights.get(), engine::NIGHTS_MAX)}</dd>
            </div>
        </dl>
    }
}
