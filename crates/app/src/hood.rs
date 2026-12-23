//! The neighbourhood sheet: every named corner, who holds it, and what taking it would cost.
//!
//! Phone first: a bottom sheet that scrolls up and down only, big touch rows, and the odds of each
//! approach shown before the player commits.

use engine::{Approach, Blocker, Holder, Player, Spend, TAKE_COST, Upgrade, corners, districts};
use leptos::prelude::*;

use crate::i18n::Lang;
use crate::map3d::rivals;
use crate::{PlayerView, WorldView};

fn approach_name(l: Lang, a: Approach) -> &'static str {
    match a {
        Approach::Force => l.of("Force", "La force"),
        Approach::Pay => l.of("Pay", "Payer"),
        Approach::Talk => l.of("Talk", "Parler"),
    }
}

fn approach_hint(l: Lang, a: Approach) -> &'static str {
    match a {
        Approach::Force => l.of(
            "Your crew walks in. Loud, and someone can get hurt.",
            "Ton équipe débarque. Ça fait du bruit, et quelqu'un peut être blessé.",
        ),
        Approach::Pay => l.of(
            "Buy it outright. If they say no, half the money is gone.",
            "L'acheter cash. S'ils refusent, la moitié de l'argent est perdue.",
        ),
        Approach::Talk => l.of(
            "Respect and a good word. Quiet, but it rarely works on a gang.",
            "Du respect et une bonne parole. Discret, mais ça marche rarement avec un gang.",
        ),
    }
}

fn blocker_text(l: Lang, b: Blocker) -> String {
    let text = match b {
        Blocker::Yours => l.of("Already yours.", "Déjà à toi."),
        Blocker::NoCrew => l.of(
            "You need a crew for this.",
            "Il te faut une équipe pour ça.",
        ),
        Blocker::NoCash => l.of("Not enough cash.", "Pas assez d'argent."),
        Blocker::NoHustle => l.of("Not enough energy left.", "Plus assez d'énergie."),
        Blocker::FirstNight => l.of(
            "Finish the First Night first.",
            "Termine d'abord la première nuit.",
        ),
        Blocker::Settling(1) => l.of(
            "Your crew is settling into the last corner. One week to go.",
            "Ton équipe s'installe au dernier coin. Encore une semaine.",
        ),
        Blocker::Settling(n) => {
            return match l {
                Lang::En => format!("Your crew is settling into the last corner. {n} weeks to go."),
                Lang::Fr => format!("Ton équipe s'installe au dernier coin. Encore {n} semaines."),
            };
        }
    };
    text.to_owned()
}

/// The colour and name of whoever holds a corner, as the player's city sees it.
struct Who {
    class: &'static str,
    ink: String,
    name: String,
}

fn who(l: Lang, w: &WorldView, p: &Player, h: Holder) -> Who {
    let owner = w.city(&p.city).and_then(|c| w.power(&c.owner));
    let rival = rivals(w, &p.city).first().copied();
    match h {
        Holder::You => Who {
            class: "you",
            ink: "var(--red)".into(),
            name: l.of("You", "Toi").into(),
        },
        Holder::Open => Who {
            class: "open",
            ink: "var(--paper)".into(),
            name: l.of("Nobody yet", "Personne").into(),
        },
        Holder::Owner => Who {
            class: "owner",
            ink: owner.map_or("#888".into(), |p| p.ink.clone()),
            name: owner.map_or_else(String::new, |p| l.pick(&p.name).to_string()),
        },
        Holder::Rival => Who {
            class: "rival",
            ink: rival.map_or("#777".into(), |p| p.ink.clone()),
            name: rival.map_or_else(
                || l.of("A rival crew", "Une bande rivale").to_string(),
                |p| l.pick(&p.name).to_string(),
            ),
        },
    }
}

/// `open` is `None` when the sheet is closed, `Some("")` for the list, `Some(id)` with a corner picked.
#[component]
pub fn CornerSheet(
    open: RwSignal<Option<String>>,
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    on_take: Callback<(String, Approach)>,
    on_spend: Callback<(Spend, String)>,
) -> impl IntoView {
    move || {
        let picked = open.get()?;
        let v = me.get()?;
        let w = world.get()?;
        let l = lang.get();
        let p = &v.player;
        let busy = v.situation.is_some();
        let held = p.owned();
        let close = move |_| open.set(None);

        let sections = districts()
            .iter()
            .map(|d| {
                let rows = corners()
                    .iter()
                    .filter(|c| c.district == d.id)
                    .map(|c| {
                        let h = p.holder(&c.id);
                        let who = who(l, &w, p, h);
                        let id = c.id.clone();
                        let selected = picked == c.id;
                        let contested = p.contested.as_deref() == Some(c.id.as_str());
                        let toggle = {
                            let id = id.clone();
                            move |_| {
                                open.set(Some(if selected { String::new() } else { id.clone() }))
                            }
                        };
                        let detail = selected.then(|| {
                            let line = fill.run(l.pick(&c.line).to_string());
                            let built = p.spot(&c.id).and_then(|s| s.upgrade);
                            let income = if h == Holder::You {
                                l.of(
                                    "Pays you ${n} at the end of each week.",
                                    "Te rapporte {n} $ à la fin de chaque semaine.",
                                )
                            } else {
                                l.of(
                                    "Would pay ${n} a week to whoever holds it.",
                                    "Rapporterait {n} $ par semaine à qui le tient.",
                                )
                            }
                            .replace("{n}", &p.take_of(&c.id).to_string());
                            let built_note = built.map(|u| match u {
                                Upgrade::Front => l.of(
                                    "Your front: the take is half again as much.",
                                    "Ta façade : la recette est augmentée de moitié.",
                                ),
                                Upgrade::Safehouse => l.of(
                                    "Your safehouse: a raid takes less and no corner.",
                                    "Ta cache : une descente prend moins et aucun coin.",
                                ),
                            });
                            let cash = p.cash;
                            let spend_button = |what: Spend, title: &'static str, hint: &'static str| {
                                p.spend_cost(what, &c.id).map(|cost| {
                                    let id = id.clone();
                                    let short = cash < cost;
                                    view! {
                                        <button class="spend" disabled=short || busy on:click=move |_| on_spend.run((what, id.clone()))>
                                            <span class="approach-top"><b>{title}</b><em class="price">{crate::i18n::money(l, cost)}</em></span>
                                            <small>{hint}</small>
                                            {short.then(|| view! { <span class="approach-why">{l.of("Not enough cash.", "Pas assez d'argent.")}</span> })}
                                        </button>
                                    }
                                })
                            };
                            let spends = if h == Holder::You {
                                view! {
                                    <div class="spends">
                                        {spend_button(Spend::Front, l.of("Open a front", "Ouvrir une façade"), l.of("A real shop out front. The weekly take is half again as much, and it hides more cash. Lost with the corner.", "Une vraie boutique en façade. La recette de la semaine augmente de moitié, et ça cache plus d'argent. Perdue avec le coin."))}
                                        {spend_button(Spend::Safehouse, l.of("Set up a safehouse", "Installer une cache"), l.of("A second stash. A raid takes less cash and no corner, and it hides a lot more cash. Lost with the corner.", "Une deuxième planque. Une descente prend moins d'argent et aucun coin, et ça cache beaucoup plus d'argent. Perdue avec le coin."))}
                                    </div>
                                }
                                .into_any()
                            } else {
                                let scouted = p.spot(&c.id).is_some_and(|s| s.scouted);
                                view! {
                                    <div class="spends">
                                        {spend_button(Spend::Scout, l.of("Ask around first", "Se renseigner d'abord"), l.of("Who stands here, and when they sleep. +15% on your next try.", "Qui tient le coin, et quand ils dorment. +15 % à ta prochaine tentative."))}
                                        {scouted.then(|| view! { <p class="corner-income">{fill.run(l.of("You asked around: +15% on your next try here.", "Tu t'es renseigné[|e] : +15 % à ta prochaine tentative ici.").to_string())}</p> })}
                                    </div>
                                }
                                .into_any()
                            };
                            let warn = contested.then(|| {
                                l.of(
                                    "They want it back. Expect a visit.",
                                    "Ils veulent le récupérer. Attends-toi à une visite.",
                                )
                            });
                            let options = (h != Holder::You).then(|| {
                                let buttons = Approach::ALL
                                    .into_iter()
                                    .map(|a| {
                                        let odds = p.odds(&c.id, a);
                                        let blocked = odds.blocker.is_some() || busy;
                                        let reason = match (busy, odds.blocker) {
                                            (_, Some(b)) => Some(blocker_text(l, b)),
                                            (true, None) => Some(l.of(
                                                "Answer the scene on screen first.",
                                                "Réponds d'abord à la scène en cours.",
                                            ).to_owned()),
                                            _ => None,
                                        };
                                        let cost = if odds.cash > 0 {
                                            l.of("${n} up front", "{n} $ d'avance")
                                                .replace("{n}", &odds.cash.to_string())
                                        } else {
                                            l.of("no cash", "sans argent").to_string()
                                        };
                                        let id = id.clone();
                                        view! {
                                            <button
                                                class="approach"
                                                disabled=blocked
                                                on:click=move |_| on_take.run((id.clone(), a))
                                            >
                                                <span class="approach-top">
                                                    <b>{approach_name(l, a)}</b>
                                                    <em class="chance">{format!("{}%", odds.chance)}</em>
                                                </span>
                                                <small>{approach_hint(l, a)}</small>
                                                <span class="approach-stats">
                                                    <span>{cost}</span>
                                                    <span>{format!("{} +{}", l.of("heat", "pression"), odds.heat)}</span>
                                                    <span>{format!("{} {}", l.of("hustle", "énergie"), TAKE_COST)}</span>
                                                </span>
                                                {reason.map(|r| view! { <span class="approach-why">{r}</span> })}
                                            </button>
                                        }
                                    })
                                    .collect_view();
                                view! { <div class="approaches">{buttons}</div> }.into_any()
                            });
                            view! {
                                <div class="corner-detail">
                                    <p>{line}</p>
                                    <p class="corner-income">{income}</p>
                                    {built_note.map(|t| view! { <p class="corner-built">{t}</p> })}
                                    {warn.map(|t| view! { <p class="corner-warn"><b>"!"</b>{t}</p> })}
                                    {spends}
                                    {options}
                                </div>
                            }
                            .into_any()
                        });
                        view! {
                            <li class="corner" class:selected=selected class:contested=contested>
                                <button
                                    class="corner-row"
                                    aria-expanded=if selected { "true" } else { "false" }
                                    on:click=toggle
                                >
                                    <i class=format!("chip holder-{}", who.class) style=format!("--holder: {}", who.ink)></i>
                                    <span class="corner-name">{l.pick(&c.name).to_string()}</span>
                                    <span class="corner-who">{who.name}</span>
                                </button>
                                {detail}
                            </li>
                        }
                        .into_any()
                    })
                    .collect_view();
                view! {
                    <section class="district">
                        <h3>{l.pick(&d.name).to_string()}</h3>
                        <p class="district-line">{fill.run(l.pick(&d.line).to_string())}</p>
                        <ul>{rows}</ul>
                    </section>
                }
            })
            .collect_view();

        Some(view! {
            <div class="sheet-scrim" on:click=close></div>
            <aside class="corner-sheet" role="dialog" aria-modal="true" aria-label=l.of("The neighbourhood", "Le quartier")>
                <header>
                    <div>
                        <h2>{l.of("The neighbourhood", "Le quartier")}</h2>
                        <p>
                            {l.of("Corners held: {n} of {all}", "Coins tenus : {n} sur {all}")
                                .replace("{n}", &held.to_string())
                                .replace("{all}", &corners().len().to_string())}
                        </p>
                    </div>
                    <button class="sheet-close" aria-label=l.of("Close", "Fermer") on:click=close>"×"</button>
                </header>
                <div class="sheet-body">{sections}</div>
            </aside>
        })
    }
}
