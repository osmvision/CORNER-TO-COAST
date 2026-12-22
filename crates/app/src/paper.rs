use engine::{Holder, News, Power, WeekReport, corner};
use leptos::prelude::*;

use crate::i18n::{self, Key, Lang, t};
use crate::{Logo, WorldView};

/// The Daily Ledger's front page, opened over the map.
#[component]
pub fn Paper(
    w: WorldView,
    lang: RwSignal<Lang>,
    open: RwSignal<bool>,
    /// The player's last closed week and their next goal, already in both languages.
    #[prop(optional)]
    week: Option<WeekReport>,
    #[prop(optional)] goal: Option<engine::Text>,
    #[prop(optional)] fill: Option<Callback<String, String>>,
) -> impl IntoView {
    let fill = move |text: String| fill.map_or(text.clone(), |f| f.run(text));
    let neighbourhood = goal.map(|goal| {
        let changes = week.as_ref().map(|r| r.changes.clone()).unwrap_or_default();
        let quiet = changes.is_empty();
        let stats = week.as_ref().map(|r| (r.week, r.cash, r.heat, r.respect, r.held, r.take, r.cut, r.walked));
        view! {
            <section class="paper-week">
                <h3 class="rule-title"><span>{move || {
                    let l = lang.get();
                    match stats {
                        Some((n, ..)) => l.of("Your block · week {n}", "Ton quartier · semaine {n}").replace("{n}", &n.to_string()),
                        None => l.of("Your block", "Ton quartier").to_string(),
                    }
                }}</span></h3>
                {stats.map(|(_, cash, heat, respect, held, take, cut, walked)| view! {
                    <p class="week-stats">{move || {
                        let l = lang.get();
                        let sign = |v: i64| if v >= 0 { format!("+{v}") } else { format!("\u{2212}{}", v.abs()) };
                        format!(
                            "{} +{take} · {} {} · {} {} · {} {} · {} {held}",
                            l.of("Corners paid", "Recette des coins"),
                            l.of("Cash", "Argent"), sign(cash),
                            l.of("Heat", "Pression"), sign(heat),
                            l.of("Respect", "Respect"), sign(respect),
                            l.of("Corners held", "Coins tenus"),
                        )
                    }}</p>
                    {(cut > 0 || walked > 0).then(|| view! {
                        <p class="week-stats">{move || {
                            let l = lang.get();
                            let mut out = Vec::new();
                            if cut > 0 {
                                out.push(format!("{} \u{2212}{cut}", l.of("The crew's cut", "La part de l'équipe")));
                            }
                            if walked > 0 {
                                out.push(format!("{} \u{2212}{walked}", l.of("Cash with nowhere to hide", "Argent sans cachette")));
                            }
                            out.join(" · ")
                        }}</p>
                    })}
                })}
                <ul class="week-changes">
                    {if quiet {
                        view! { <li class="quiet">{move || lang.get().of("No corner changed hands this week.", "Aucun coin n'a changé de main cette semaine.")}</li> }.into_any()
                    } else {
                        changes.into_iter().filter_map(|ch| {
                            let c = corner(&ch.corner)?;
                            let mine = ch.to == Holder::You;
                            let who = match if mine { ch.from } else { ch.to } {
                                Holder::Owner => "{power}",
                                Holder::Rival => "{rival}",
                                _ => "",
                            };
                            let name = c.name.clone();
                            Some(view! {
                                <li class:gained=mine class:lost=!mine>{move || {
                                    let l = lang.get();
                                    let line = match (mine, who.is_empty()) {
                                        (true, true) => l.of("Taken: {c}.", "Pris : {c}.").to_string(),
                                        (true, false) => l.of("Taken from {who}: {c}.", "Pris à {who} : {c}.").replace("{who}", who),
                                        (false, true) => l.of("Lost: {c}.", "Perdu : {c}.").to_string(),
                                        (false, false) => l.of("Lost to {who}: {c}.", "Perdu au profit de {who} : {c}.").replace("{who}", who),
                                    };
                                    fill(line.replace("{c}", l.pick(&name)))
                                }}</li>
                            })
                        }).collect_view().into_any()
                    }}
                </ul>
                <p class="week-goal"><b>{move || lang.get().of("Next", "Prochaine étape")}</b>{move || fill(lang.get().pick(&goal).to_string())}</p>
            </section>
        }
    });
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
    ranked.sort_by_key(|(p, held)| std::cmp::Reverse((*held, p.cash)));
    // Before the first week closes nobody has earned anything: sixteen zeros say nothing.
    let rich = ranked.iter().any(|(p, _)| p.cash != 0);
    let tx = move |k: Key| move || t(lang.get(), k);
    let (date, era) = (w.date, w.era);
    let wire: Vec<News> = w.news.iter().rev().map(|e| e.news.clone()).collect();
    let lead = wire
        .iter()
        .find(|n| matches!(n, News::Takeover { .. }))
        .cloned();
    let deck = if lead.is_some() {
        Key::TurfDeck
    } else {
        Key::Deck
    };
    let headline = {
        let w = w.clone();
        move || {
            let l = lang.get();
            lead.as_ref().map_or_else(
                || t(l, Key::Headline).to_string(),
                |n| w.headline(l, n).to_uppercase(),
            )
        }
    };

    view! {
        <div class="paper-backdrop" on:click=move |_| open.set(false)>
            <article class="paper" role="dialog" aria-modal="true" aria-label="The Daily Ledger" on:click=|ev| ev.stop_propagation()>
                <button class="close" on:click=move |_| open.set(false)>{tx(Key::ClosePaper)}</button>
                <h1 class="masthead">"The Daily Ledger"</h1>
                <div class="paper-dateline">
                    <span>{move || i18n::era(lang.get(), era)}</span>
                    <b>{move || i18n::dateline(lang.get(), &date)}</b>
                    <span>{tx(Key::Price)}</span>
                </div>
                <h2 class="headline">{headline}</h2>
                <p class="deck">{tx(deck)}</p>
                {neighbourhood}
                <div class="paper-body">
                    <section class="paper-story">
                        <h3 class="rule-title"><span>{tx(Key::TurfWire)}</span></h3>
                        {if wire.is_empty() {
                            view! { <p class="wire-quiet">{tx(Key::QuietWire)}</p> }.into_any()
                        } else {
                            view! {
                                <ul class="wire">
                                    {wire.into_iter().take(6).map(|n| {
                                        let w = w.clone();
                                        let took = matches!(n, News::Takeover { .. });
                                        view! { <li class:took=took>{move || w.headline(lang.get(), &n)}</li> }
                                    }).collect_view()}
                                </ul>
                            }.into_any()
                        }}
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
                                            {rich.then(|| view! { <span>{move || i18n::money(lang.get(), p.cash)}</span> })}
                                            <span>{move || format!("{held} {}", t(lang.get(), Key::CitiesHeld))}</span>
                                        </div>
                                    </li>
                                }
                            }).collect_view()}
                        </ol>
                    </section>
                </div>
                <small class="paper-credit">{crate::map3d::ATLAS_CREDIT}</small>
            </article>
        </div>
    }
}
