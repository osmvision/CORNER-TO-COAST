use std::collections::VecDeque;
use std::time::Duration;

use engine::{Event, EventKind, Job, Recap, Text, titles};
use leptos::prelude::*;

use crate::cast;
use crate::i18n::{self, Key, Lang, t};
use crate::{PlayerView, WorldView, leaderboard};

fn tr(lang: Lang, key: Key, pairs: &[(&str, String)]) -> String {
    pairs.iter().fold(t(lang, key).to_string(), |s, (k, v)| {
        s.replace(&format!("{{{k}}}"), v)
    })
}

#[component]
pub fn RepBar(me: RwSignal<Option<PlayerView>>, lang: RwSignal<Lang>) -> impl IntoView {
    let state = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()
                .map(|m| (m.player.rep, m.player.level(), m.player.identity.gender))
        })
    });
    move || {
        let (rep, level, g) = state.get()?;
        let say = move |l: Lang, x: &engine::Text| engine::gendered(l.pick(x), g);
        let all = titles();
        let cur = &all[level];
        let next = all.get(level + 1);
        let pct = next.map_or(100.0, |n| {
            f64::from(rep - cur.rep) / f64::from((n.rep - cur.rep).max(1)) * 100.0
        });
        Some(view! {
            <div class="rank">
                <span class="title-badge">{move || say(lang.get(), &cur.name)}</span>
                <div class="repbar"><div style=format!("width: {pct:.1}%")></div></div>
                <small>
                    {move || match next {
                        Some(n) => tr(lang.get(), Key::NextTitle, &[("title", say(lang.get(), &n.name)), ("n", n.rep.to_string())]),
                        None => t(lang.get(), Key::TopTitle).to_string(),
                    }}
                </small>
            </div>
        })
    }
}

#[component]
pub fn JobsPanel(me: RwSignal<Option<PlayerView>>, lang: RwSignal<Lang>) -> impl IntoView {
    let jobs = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()
                .map(|m| m.player.jobs.clone())
                .unwrap_or_default()
        })
    });
    let progress = move |key: &str| {
        jobs.with(|js| {
            js.iter()
                .find(|j| j.text.en == key)
                .map_or((0, 1), |j| (j.progress, j.target.max(1)))
        })
    };
    view! {
        <section class="panel jobs">
            <h3>{move || t(lang.get(), Key::Jobs)}</h3>
            <Show when=move || jobs.with(|j| !j.is_empty()) fallback=move || view! { <p class="empty">{move || t(lang.get(), Key::JobsLocked)}</p> }>
                <ul>
                    <For each=move || jobs.get() key=|j: &Job| j.text.en.clone() let:j>
                        {
                            let key = j.text.en.clone();
                            let k2 = key.clone();
                            let k3 = key.clone();
                            let text = j.text.clone();
                            view! {
                                <li class:close=move || { let (p, t) = progress(&key); p + 1 >= t }>
                                    <p>{move || lang.get().pick(&text).to_string()}</p>
                                    <div class="jobbar"><div style=move || { let (p, t) = progress(&k2); format!("width: {}%", p * 100 / t) }></div></div>
                                    <span class="pay">{format!("{} · +{} rep", i18n::money(j.cash), j.rep)}</span>
                                    <b>{move || { let (p, t) = progress(&k3); format!("{p}/{t}") }}</b>
                                </li>
                            }
                        }
                    </For>
                </ul>
            </Show>
        </section>
    }
}

/// Plays the player's new events one at a time.
#[component]
pub fn Celebration(
    queue: RwSignal<VecDeque<Event>>,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
) -> impl IntoView {
    move || {
        let e = queue.with(|q| q.front().cloned())?;
        let seq = e.seq;
        let next = move || {
            queue.update(|q| {
                if q.front().is_some_and(|f| f.seq == seq) {
                    q.pop_front();
                }
            })
        };
        let pick = move |x: Text| move || lang.get().pick(&x).to_string();
        let tx = move |k: Key| move || t(lang.get(), k);
        let big = |kicker: AnyView, title: AnyView, body: AnyView, class: &'static str| {
            view! {
                <div class=format!("celebrate big {class}") on:click=move |_| next()>
                    <div class="cel-burst"></div>
                    <img class="cel-face" src="/cast/pops.webp" alt=""/>
                    <section class="cel-card">
                        <span class="cel-kicker">{kicker}</span>
                        <h2 class="cel-title">{title}</h2>
                        {body}
                        <button class="primary" autofocus>{tx(Key::Continue)}</button>
                    </section>
                </div>
            }
            .into_any()
        };
        let small = |body: AnyView, class: &'static str, ms: u64| {
            set_timeout(next, Duration::from_millis(ms));
            view! { <div class=format!("celebrate small {class}") on:click=move |_| next()>{body}</div> }.into_any()
        };
        Some(match e.kind {
            EventKind::LevelUp { title, reward, .. } => big(
                tx(Key::Promoted).into_any(),
                pick(title).into_any(),
                view! { <p>{pick(reward)}</p> }.into_any(),
                "level",
            ),
            EventKind::PageFound { page, title, teaser } => view! {
                <div class="celebrate big page" on:click=move |_| next()>
                    <div class="cel-burst"></div>
                    <section class="torn">
                        <span class="cel-kicker">{move || tr(lang.get(), Key::PageOf, &[("n", page.to_string())])}</span>
                        <h2 class="cel-title">{pick(title)}</h2>
                        <p class="teaser">{move || format!("\u{201c}{}\u{201d}", lang.get().pick(&teaser))}</p>
                        <button class="primary" autofocus>{tx(Key::Continue)}</button>
                    </section>
                </div>
            }
            .into_any(),
            EventKind::SetComplete { name, bonus, .. } => big(
                tx(Key::SetSealed).into_any(),
                pick(name).into_any(),
                view! { <p>{pick(bonus)}</p> }.into_any(),
                "set",
            ),
            EventKind::BookComplete { rep } => big(
                tx(Key::BookDone).into_any(),
                format!("+{rep} rep").into_any(),
                ().into_any(),
                "book",
            ),
            EventKind::JobDone { job, cash, rep, lucky } => small(
                view! {
                    <span class="done-stamp">{tx(Key::Done)}</span>
                    <p>{pick(job)}</p>
                    <b>{format!("+{} · +{rep} rep", i18n::money(cash))}</b>
                    {lucky.then(|| view! { <p class="lucky">{tx(Key::Lucky)}</p> })}
                }
                .into_any(),
                "job",
                6000,
            ),
            EventKind::Echo { year, who, choice, text, tone } => {
                let member = cast::find(&who);
                let at = engine::date_at(e.tick).year;
                let say = move |x: &Text| fill.run(lang.get().pick(x).to_string());
                let class = match tone {
                    engine::Tone::Good => "good",
                    engine::Tone::Bad => "bad",
                    engine::Tone::Plain => "plain",
                };
                view! {
                    <div class=format!("celebrate echo {class}") on:click=move |_| next()>
                        <section class="echo-card" role="dialog" aria-modal="true" aria-labelledby="echo-year">
                            {member.and_then(|m| m.src_in(at)).map(|src| view! { <img class="echo-face" src=src alt=""/> })}
                            <h2 id="echo-year" class="echo-year">{year}</h2>
                            <p class="echo-choice">
                                <small>{move || lang.get().of("You chose", "Ton choix")}</small>
                                <q>{move || say(&choice).trim_matches(['"', '«', '»', ' ', '\u{a0}']).to_string()}</q>
                            </p>
                            <p class="echo-text">{move || say(&text)}</p>
                            <button class="primary" autofocus>{tx(Key::Continue)}</button>
                        </section>
                    </div>
                }
                .into_any()
            }
            EventKind::Shift { streak, cash, rep, grace } => small(
                view! {
                    <div class="punch big-punch">
                        {(1..=7u32).map(|d| view! { <i class:on={d < streak.min(7)} class:slam={d == streak.min(7)}>{d}</i> }).collect_view()}
                    </div>
                    <b>{format!("+{} · +{rep} rep", i18n::money(cash))}</b>
                    {grace.then(|| view! { <p>{tx(Key::StreakHeld)}</p> })}
                }
                .into_any(),
                "shift-done",
                6000,
            ),
        })
    }
}

#[component]
pub fn RecapCard(
    recap: RwSignal<Option<Recap>>,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    /// A week closed while the player was away: offer the paper that reports it.
    weekly: Signal<bool>,
    on_paper: Callback<()>,
) -> impl IntoView {
    move || {
        let r = recap.get()?;
        let close = move |_| recap.set(None);
        let money = |v: i64| {
            format!(
                "{}{}",
                if v >= 0 { "+" } else { "\u{2212}" },
                i18n::money(v.abs())
            )
        };
        let num = |v: i64| format!("{v:+}");
        let stats: Vec<(Key, String, bool)> = [
            (Key::Cash, r.cash, money(r.cash)),
            (Key::Corners, r.corners, num(r.corners)),
            (Key::Crew, r.crew, num(r.crew)),
            (Key::Rep, r.rep, num(r.rep)),
            (Key::Respect, r.respect, num(r.respect)),
            (Key::Heat, r.heat, num(r.heat)),
        ]
        .into_iter()
        .filter(|(_, v, _)| *v != 0)
        .map(|(k, v, s)| (k, s, if matches!(k, Key::Heat) { v < 0 } else { v > 0 }))
        .collect();
        let entries: Vec<_> = r.entries.iter().rev().take(5).cloned().collect();
        let rested = r.hustle >= r.hustle_max;
        Some(view! {
            <div class="recap-wash" on:click=close>
                <section class="recap" on:click=|ev| ev.stop_propagation()>
                    <span class="cel-kicker">{move || t(lang.get(), Key::Away)}</span>
                    <h2>{move || tr(lang.get(), Key::AwayTurns, &[("n", r.ticks.to_string())])}</h2>
                    <dl>
                        {stats.into_iter().enumerate().map(|(i, (k, s, good))| view! {
                            <div style=format!("--i: {i}") class:good=good class:bad=!good>
                                <dt>{move || t(lang.get(), k)}</dt><dd>{s}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                    <ol>
                        {entries.into_iter().map(|e| view! { <li class=if e.tone == engine::Tone::Bad { "bad" } else { "" }>{move || fill.run(lang.get().pick(&e.text).to_string())}</li> }).collect_view()}
                    </ol>
                    {r.situation_waiting.then(|| view! { <p class="nudge">{move || t(lang.get(), Key::Waiting)}</p> })}
                    {rested.then(|| view! { <p class="nudge">{move || t(lang.get(), Key::CrewRested)}</p> })}
                    {move || weekly.get().then(|| view! {
                        <button class="primary" on:click=move |_| { recap.set(None); on_paper.run(()); }>
                            {move || lang.get().of("Read this week's paper", "Lire le journal de la semaine")}
                        </button>
                    })}
                    <button class:primary=move || !weekly.get() on:click=close>{move || t(lang.get(), Key::Continue)}</button>
                </section>
            </div>
        })
    }
}

#[component]
pub fn StreetBoard(
    pid: Option<String>,
    city: Option<String>,
    world: WorldView,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let board = RwSignal::new("Rep");
    let local = RwSignal::new(false);
    let has_city = city.is_some();
    let data = LocalResource::new(move || {
        let (b, l) = (board.get(), local.get());
        let id = pid.clone().unwrap_or_default();
        let c = if l {
            city.clone().unwrap_or_default()
        } else {
            String::new()
        };
        async move { leaderboard(id, b.to_string(), c).await.ok() }
    });
    let tab = move |b: &'static str, k: Key| {
        view! { <button class:on=move || board.get() == b on:click=move |_| board.set(b)>{move || t(lang.get(), k)}</button> }
    };
    let fmt = move |v: i64| {
        if board.get_untracked() == "Cash" {
            i18n::money(v)
        } else {
            v.to_string()
        }
    };
    view! {
        <section class="street">
            <h3 class="rule-title"><span>{move || t(lang.get(), Key::Street)}</span></h3>
            <div class="tabs">
                {tab("Rep", Key::BoardRep)}
                {tab("Cash", Key::BoardCash)}
                {tab("Corners", Key::BoardCorners)}
                {has_city.then(|| view! {
                    <button class="scope" on:click=move |_| local.update(|l| *l = !*l)>
                        {move || t(lang.get(), if local.get() { Key::YourCity } else { Key::Nationwide })}
                    </button>
                })}
            </div>
            {move || data.get().flatten().map(|lb| {
                let world = world.clone();
                let rows = lb.top.iter().chain(lb.you.iter().filter(|y| !lb.top.iter().any(|r| r.you && r.place == y.place))).cloned().collect::<Vec<_>>();
                let gap = lb.gap.zip(lb.you.as_ref().map(|y| y.place.saturating_sub(1)));
                if rows.is_empty() {
                    return view! { <p class="empty">{move || t(lang.get(), Key::NobodyYet)}</p> }.into_any();
                }
                view! {
                    <ol class="board">
                        {rows.into_iter().map(|r| {
                            let place_name = world.city(&r.city).map(|c| c.name.clone()).unwrap_or(r.city.clone());
                            let title = r.title.clone();
                            view! {
                                <li class:you=r.you>
                                    <b class="place">{format!("#{}", r.place)}</b>
                                    <div class="who">
                                        <b>{r.name.clone()}{(!r.nickname.is_empty()).then(|| format!(" \u{201c}{}\u{201d}", r.nickname))}</b>
                                        <span>{move || format!("{} · {place_name}", lang.get().pick(&title))}</span>
                                    </div>
                                    <span class="val">{fmt(r.value)}</span>
                                </li>
                            }
                        }).collect_view()}
                    </ol>
                    {gap.filter(|(_, p)| *p > 0).map(|(g, p)| view! {
                        <p class="nudge">{move || tr(lang.get(), Key::Behind, &[("gap", fmt(g)), ("place", p.to_string())])}</p>
                    })}
                }.into_any()
            })}
        </section>
    }
}
