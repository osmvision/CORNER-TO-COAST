//! The resource strip under the masthead: what the player has, always in sight, the way a
//! strategy map keeps its resources along the top. Cash, pressure, respect, standing in the
//! neighbourhood, corners and the energy left this week.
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
    let prev_heat = StoredValue::new(heat.get_untracked());
    let word = move |k: Key| t(lang.get(), k);

    view! {
        <dl class="resbar" aria-label=move || lang.get().of("Your resources", "Tes ressources")>
            <div class="res res-cash">
                <dt><span>{move || word(Key::Cash)}</span></dt>
                <dd><Ticker value=cash money=lang/></dd>
            </div>
            <div class="res res-heat" class:hot=move || { heat.get() >= 60 }>
                <dt><i aria-hidden="true">"▲"</i><span>{move || word(Key::Heat)}</span></dt>
                <dd>
                    <Ticker value=heat/>
                    {move || {
                        let h = heat.get();
                        let from = prev_heat.get_value();
                        prev_heat.set_value(h);
                        view! {
                            <span class="res-bar" class:rising={h > from} aria-hidden="true">
                                <span style=format!("--from: {from}%; --to: {h}%")></span>
                            </span>
                        }
                    }}
                </dd>
            </div>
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
        </dl>
    }
}
