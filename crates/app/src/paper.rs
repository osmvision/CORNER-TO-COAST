use engine::Power;
use leptos::prelude::*;

use crate::i18n::{self, Key, Lang, t};
use crate::rise::StreetBoard;
use crate::{Logo, WorldView};

/// The Daily Ledger's front page, opened over the map.
#[component]
pub fn Paper(
    w: WorldView,
    lang: RwSignal<Lang>,
    open: RwSignal<bool>,
    pid: Option<String>,
    city: Option<String>,
) -> impl IntoView {
    let mut ranked: Vec<(Power, usize)> = w
        .powers
        .iter()
        .map(|p| {
            (
                p.clone(),
                w.cities.iter().filter(|c| c.owner == p.id).count(),
            )
        })
        .collect();
    ranked.sort_by_key(|(p, _)| std::cmp::Reverse(p.cash));
    let tx = move |k: Key| move || t(lang.get(), k);
    let (date, era) = (w.date, w.era);
    let world = w.clone();

    view! {
        <div class="paper-backdrop" on:click=move |_| open.set(false)>
            <article class="paper" on:click=|ev| ev.stop_propagation()>
                <button class="close" on:click=move |_| open.set(false)>{tx(Key::ClosePaper)}</button>
                <h1 class="masthead">"The Daily Ledger"</h1>
                <div class="paper-dateline">
                    <span>{move || i18n::era(lang.get(), era)}</span>
                    <b>{move || i18n::dateline(lang.get(), &date)}</b>
                    <span>{tx(Key::Price)}</span>
                </div>
                <h2 class="headline">{tx(Key::Headline)}</h2>
                <p class="deck">{tx(Key::Deck)}</p>
                <div class="paper-body">
                    <section class="paper-story">
                        <h3 class="rule-title"><span>{tx(Key::StorySection)}</span></h3>
                        <h4>{tx(Key::TableTitle)}</h4><p>{tx(Key::TableBody)}</p>
                        <h4>{tx(Key::BookTitle)}</h4><p>{tx(Key::BookBody)}</p>
                        <h4>{tx(Key::HaleTitle)}</h4><p>{tx(Key::HaleBody)}</p>
                    </section>
                    <section>
                        <h3 class="rule-title"><span>{tx(Key::PowersSection)}</span></h3>
                        <ol class="powers">
                            {ranked.into_iter().map(|(p, held)| {
                                let name = p.name.clone();
                                view! {
                                    <li>
                                        <Logo id=p.id.clone() size=40/>
                                        <div class="who">
                                            <b>{move || lang.get().pick(&name).to_string()}</b>
                                            <span>{p.boss.clone()}</span>
                                        </div>
                                        <div class="num">
                                            <span>{i18n::money(p.cash)}</span>
                                            <span>{move || format!("{held} {}", t(lang.get(), Key::CitiesHeld))}</span>
                                        </div>
                                    </li>
                                }
                            }).collect_view()}
                        </ol>
                    </section>
                </div>
                {pid.is_some().then(|| view! { <StreetBoard pid city world lang/> })}
            </article>
        </div>
    }
}
