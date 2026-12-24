//! The cities on the page: going after one, running it, and the deals with other gangs, all inside the sheet of the
//! city that was tapped, plus one line above the moves while something is going on.

use engine::{GRIP_LOW, Order, Plan, Policy, Reason, SHAKY, Table, YOU};
use leptos::prelude::*;

use crate::i18n::{self, Lang, money};
use crate::{PlayerView, WorldView};

pub fn table(w: &WorldView) -> Table<'_> {
    Table {
        tick: w.tick,
        cities: &w.cities,
        powers: &w.powers,
        intents: &w.intents,
    }
}

/// The next step, and the city to open for it.
pub fn next_step(w: Option<&WorldView>, m: &PlayerView) -> (engine::Text, Option<String>) {
    w.map_or_else(
        || (m.player.goal(), None),
        |w| table(w).next_step(&m.player),
    )
}

fn plan_name(l: Lang, p: Plan) -> &'static str {
    match p {
        Plan::Force => l.of("Muscle", "Gros bras"),
        Plan::Buy => l.of("Money", "Argent"),
        Plan::Inside => l.of("An insider", "Une taupe"),
    }
}

fn plan_line(l: Lang, p: Plan) -> &'static str {
    match p {
        Plan::Force => l.of("Loud. Brings police.", "Bruyant. Attire la police."),
        Plan::Buy => l.of("Fast and quiet, but dear.", "Rapide et discret, mais cher."),
        Plan::Inside => l.of(
            "Cheap, slow, can be caught.",
            "Pas cher, lent, peut se faire prendre.",
        ),
    }
}

fn policy_name(l: Lang, p: Policy) -> &'static str {
    match p {
        Policy::Squeeze => l.of("Shake down", "Racketter"),
        Policy::Steady => l.of("Take a cut", "Prendre ta part"),
        Policy::Protect => l.of("Look after", "Protéger"),
    }
}

fn policy_line(l: Lang, p: Policy) -> &'static str {
    match p {
        Policy::Squeeze => l.of("More money, less grip", "Plus d'argent, moins d'emprise"),
        Policy::Steady => l.of("A bit of both", "Un peu des deux"),
        Policy::Protect => l.of("Less money, more grip", "Moins d'argent, plus d'emprise"),
    }
}

fn count(l: Lang, weeks: i64) -> String {
    match weeks {
        1 => l.of("1 week", "1 semaine").into(),
        n => format!("{n} {}", l.of("weeks", "semaines")),
    }
}

fn signed(n: i64) -> String {
    if n < 0 {
        format!("\u{2212}{}", -n)
    } else {
        format!("+{n}")
    }
}

/// What helps and what hurts, biggest first.
fn why(l: Lang, mut reasons: Vec<Reason>) -> impl IntoView {
    reasons.sort_by_key(|r| (r.n < 0, -r.n.abs()));
    view! {
        <ul class="war-why">
            {reasons.into_iter().map(|r| view! {
                <li class:minus={r.n < 0}><b>{signed(r.n)}</b>" "{l.pick(&r.name).to_string()}</li>
            }).collect_view()}
        </ul>
    }
}

fn front(l: Lang, n: i64) -> impl IntoView {
    view! {
        <div class="war-front" role="img" aria-label=format!("{} {n}/100", l.of("The street", "La rue"))>
            <i style=format!("width: {}%", n.clamp(0, 100))></i>
        </div>
    }
}

/// Everything the player can do about one city. `None` when the country is still closed to them.
#[allow(clippy::too_many_arguments)]
pub fn desk(
    l: Lang,
    w: &WorldView,
    m: &PlayerView,
    city: &str,
    plan: RwSignal<Plan>,
    lead: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
    on_order: Callback<Order>,
) -> Option<AnyView> {
    let (p, t) = (&m.player, table(w));
    let c = t.city(city)?;
    if !p.empire_open() {
        let text = l.of(
            "Taking a whole city is for a boss: hold two districts first. Until then, you can walk in and rob their places.",
            "Prendre une ville entière, c'est pour un boss : tiens d'abord deux quartiers. En attendant, tu peux entrer et braquer leurs affaires.",
        );
        return Some(view! { <p class="war-note">{text}</p> }.into_any());
    }
    let order = move |o: Order| on_order.run(o);
    let locked = m.situation.is_some() || p.in_prison();
    let cash = p.cash;
    let off = move |closed: bool| move || busy.get() || closed || locked;

    // A city the player rules.
    if c.owner == YOU {
        let h = p.empire.hold(city)?.clone();
        let raid = t.attack().filter(|i| i.city == city).map(|i| {
            let risk = t.risk(p, i);
            let weeks = i.due.saturating_sub(w.tick).div_ceil(engine::TICKS_PER_WEEK).max(1);
            let cost = t.dig_cost(p, city);
            let who = w.power_name(l, &i.power);
            let id = h.city.clone();
            view! {
                <div class="war-alarm">
                    <p><b>{l.of("Attack in {n}", "Attaque dans {n}").replace("{n}", &count(l, weeks as i64))}</b>" · "{who}</p>
                    <p>{l.of("Risk of losing the city:", "Risque de perdre la ville :")}" "<b>{format!("{risk}\u{202f}%")}</b></p>
                    {if h.dug_in {
                        view! { <p>{l.of("The city is ready.", "La ville est prête.")}</p> }.into_any()
                    } else {
                        view! {
                            <button class="primary" disabled=off(cash < cost) on:click=move |_| order(Order::DigIn { city: id.clone() })>
                                {l.of("Get ready", "Préparer la défense")}" · "{money(l, cost)}
                            </button>
                        }.into_any()
                    }}
                </div>
            }
        });
        let cut = !t.linked(p).contains(city);
        let grip = h.grip;
        let policies = Policy::ALL
            .map(|x| {
                let id = h.city.clone();
                let mut as_if = h.clone();
                as_if.policy = x;
                let pays = t.take_of(p, &as_if);
                view! {
                    <button type="button" class="war-pick" class:on={h.policy == x} aria-pressed=(h.policy == x).to_string()
                        disabled=off(h.policy == x)
                        on:click=move |_| order(Order::Rule { city: id.clone(), policy: x })>
                        <b>{policy_name(l, x)}</b>
                        <span>{money(l, pays)}" / "{l.of("wk", "sem.")}</span>
                        <small>{policy_line(l, x)}</small>
                    </button>
                }
            })
            .collect_view();
        let chief = match &h.chief {
            Some(c) => {
                let id = h.city.clone();
                let shaky = c.loyalty < SHAKY;
                view! {
                    <p class="war-chief" class:shaky=shaky>
                        <span><b>{c.name.clone()}</b>" · "{i18n::trait_name(l, c.trait_)}" · "{l.of("loyalty", "loyauté")}" "{c.loyalty}</span>
                        <button type="button" class="link" disabled=off(false)
                            on:click=move |_| order(Order::Chief { city: id.clone(), name: String::new() })>
                            {l.of("Call back", "Rappeler")}
                        </button>
                    </p>
                    {shaky.then(|| view! { <p class="war-note">{l.of(
                        "This one may walk off with the city. Protect it, or change who runs it.",
                        "Cette personne pourrait partir avec la ville. Protège-la, ou change qui la dirige.",
                    )}</p> })}
                }
                .into_any()
            }
            None => {
                let free: Vec<_> = p.crew.iter().filter(|m| !m.hurt).cloned().collect();
                let none = free.is_empty();
                view! {
                    <p class="war-note">{if none {
                        l.of("Nobody runs it, and it slips away. Recruit someone.", "Personne ne la dirige, et elle t'échappe. Recrute quelqu'un.")
                    } else {
                        l.of("Nobody runs it, and it slips away. Send someone:", "Personne ne la dirige, et elle t'échappe. Envoie quelqu'un :")
                    }}</p>
                    <div class="war-row leads">
                        {free.into_iter().map(|m| {
                            let (id, name) = (h.city.clone(), m.name.clone());
                            view! {
                                <button type="button" class="war-pick" disabled=off(false)
                                    on:click=move |_| order(Order::Chief { city: id.clone(), name: name.clone() })>
                                    <b>{m.name.clone()}</b><small>{i18n::trait_name(l, m.trait_)}" · "{m.loyalty}</small>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
        };
        return Some(
            view! {
                <section class="war">
                    {raid}
                    <h3>{l.of("Your grip", "Ton emprise")}" · "{grip}"/100"</h3>
                    <div class="war-front" class:low={grip < GRIP_LOW} role="img" aria-label=format!("{grip}/100")><i style=format!("width: {grip}%")></i></div>
                    {cut.then(|| view! { <p class="war-note">{l.of(
                        "Cut off from home: it pays half. Win back a road to your own city.",
                        "Coupée de chez toi : elle paie moitié moins. Rouvre une route vers ta ville.",
                    )}</p> })}
                    <div class="war-row">{policies}</div>
                    <h3>{l.of("Who runs it", "Qui la dirige")}</h3>
                    {chief}
                </section>
            }
            .into_any(),
        );
    }

    // The war going on here.
    if let Some(war) = p.empire.war.as_ref().filter(|x| x.city == city) {
        let f = t.forecast(p, city, war.plan, &war.lead)?;
        let cost = t.push_cost(p);
        let pushed = war.pushed;
        let end = match f.weeks(war.front) {
            _ if war.front >= 100 => l
                .of(
                    "It is won: the city is yours at the week's end.",
                    "C'est gagné : la ville est à toi en fin de semaine.",
                )
                .into(),
            Some(n) => l
                .of(
                    "About {n} to go, if it lasts.",
                    "Encore {n} environ, si ça continue.",
                )
                .replace("{n}", &count(l, n)),
            None => l
                .of(
                    "You are losing the street. Send more people, or drop it.",
                    "Tu perds la rue. Envoie du monde, ou laisse tomber.",
                )
                .into(),
        };
        return Some(
            view! {
                <section class="war">
                    <h3>{l.of("Their places", "Leurs affaires")}" · "{war.taken().len()}" / 4"</h3>
                    {front(l, war.front)}
                    <p class="war-note">{l.of("Go in and take the next one yourself: it is the fastest way.", "Entre et prends la suivante toi-même : c'est le plus rapide.")}</p>
                    <p>
                        <b>{war.lead.name.clone()}</b>" · "{plan_name(l, war.plan)}
                        {(war.weeks > 0).then(|| format!(" · {} {}", signed(war.swing), l.of("last week", "la semaine passée")))}
                    </p>
                    <p>{end}</p>
                    {why(l, f.reasons)}
                    <button class="primary" disabled=off(pushed || cash < cost) on:click=move |_| order(Order::Push)>
                        {if pushed {
                            l.of("More people sent this week", "Du monde envoyé cette semaine").to_string()
                        } else {
                            format!("{} · {}", l.of("Send more people", "Envoyer du monde"), money(l, cost))
                        }}
                    </button>
                    <button type="button" class="link" disabled=off(false) on:click=move |_| order(Order::PullBack)>
                        {l.of("Drop it and save part of the money", "Laisser tomber et sauver une partie de l'argent")}
                    </button>
                </section>
            }
            .into_any(),
        );
    }

    let pact = p.empire.pact(&c.owner, w.tick);
    let gang = c.owner.clone();
    let deal = {
        let ally = pact.is_some_and(|k| k.ally);
        let left = pact.map(|k| (k.until - w.tick).div_ceil(engine::TICKS_PER_WEEK));
        let at_war = p.empire.war.as_ref().is_some_and(|x| x.power == gang);
        let offer = |ally: bool| {
            let (cost, power) = (t.pact_cost(p, &gang, ally), gang.clone());
            let name = if ally {
                l.of("Ally, one year", "Alliance, un an")
            } else {
                l.of("Truce, six months", "Trêve, six mois")
            };
            view! {
                <button type="button" class="war-pick" disabled=off(cash < cost)
                    on:click=move |_| order(Order::Pact { power: power.clone(), ally })>
                    <b>{name}</b><span>{money(l, cost)}</span>
                    <small>{if ally {
                        l.of("They back you in the city next door", "Ils t'aident dans la ville d'à côté")
                    } else {
                        l.of("No attacks, either way", "Aucune attaque, des deux côtés")
                    }}</small>
                </button>
            }
        };
        (!at_war).then(|| {
            view! {
                <section class="war">
                    <h3>{l.of("Talk to them", "Leur parler")}</h3>
                    {left.map(|n| view! { <p class="war-note">{if ally {
                        l.of("Your ally for {n} more.", "Ton allié pour encore {n}.")
                    } else {
                        l.of("At peace for {n} more.", "En paix pour encore {n}.")
                    }.replace("{n}", &count(l, n as i64))}</p> })}
                    <div class="war-row">
                        {left.is_none().then(|| offer(false))}
                        {(!ally).then(|| offer(true))}
                    </div>
                </section>
            }
        })
    };

    let near = t.targets(p).iter().any(|x| x.id == city);
    let settling = t.settling(p);
    let blocked = if !near && p.empire.holds.is_empty() {
        let home = w.city(&p.city).map_or("", |c| &*c.name);
        Some(
            l.of(
                "Take {city} first: it is your way out.",
                "Prends d'abord {city} : tout part de là.",
            )
            .replace("{city}", home),
        )
    } else if !near {
        Some(
            l.of(
                "Too far. Take a city next to it first.",
                "Trop loin. Prends d'abord une ville voisine.",
            )
            .into(),
        )
    } else if pact.is_some() {
        Some(
            l.of(
                "You gave your word: nobody touches them while the deal holds.",
                "Tu as donné ta parole : on ne les touche pas tant que l'accord tient.",
            )
            .into(),
        )
    } else if let Some(x) = &p.empire.war {
        let other = w.city(&x.city).map_or("", |c| &*c.name);
        Some(
            l.of(
                "One city at a time: finish {city} first.",
                "Une ville à la fois : finis d'abord {city}.",
            )
            .replace("{city}", other),
        )
    } else if settling > 0 {
        Some(
            l.of(
                "Your last city is still getting used to you. Next one in {n}.",
                "Ta dernière ville s'habitue encore à toi. La prochaine dans {n}.",
            )
            .replace("{n}", &count(l, settling as i64)),
        )
    } else if !p.crew.iter().any(|m| !m.hurt) {
        Some(
            l.of(
                "You need someone to lead it. Recruit first.",
                "Il te faut quelqu'un pour mener. Recrute d'abord.",
            )
            .into(),
        )
    } else {
        None
    };
    if let Some(text) = blocked {
        return Some(view! { <p class="war-note">{text}</p>{deal} }.into_any());
    }

    // Planning it.
    let how = plan.get();
    let pace = |m: &engine::CrewMember| t.forecast(p, city, how, m).map_or(i64::MIN, |f| f.pace);
    let free: Vec<_> = p.crew.iter().filter(|m| !m.hurt).collect();
    let picked = lead.get();
    let chosen = (free.iter().find(|m| Some(&m.name) == picked.as_ref()))
        .or_else(|| free.iter().max_by_key(|m| pace(m)))?;
    let f = t.forecast(p, city, how, chosen)?;
    let (cost, name, id) = (f.cost, chosen.name.clone(), c.id.clone());
    let poor = cash < cost;
    let tired = p.hustle < engine::WAR_HUSTLE;
    let verdict = match f.weeks(engine::FRONT_START) {
        Some(n) => if f.pace >= 6 {
            l.of("Good odds: about {n}.", "Bien parti : environ {n}.")
        } else {
            l.of(
                "Slow: about {n}, less if you go yourself.",
                "Lent : environ {n}, moins si tu y vas toi-même.",
            )
        }
        .replace("{n}", &count(l, n)),
        None => l
            .of("You would lose this one.", "Celle-là, tu la perdrais.")
            .into(),
    };
    let plans = Plan::ALL
        .map(|x| {
            let price = t.forecast(p, city, x, chosen).map_or(0, |f| f.cost);
            view! {
                <button type="button" class="war-pick" class:on={x == how} aria-pressed=(x == how).to_string()
                    on:click=move |_| plan.set(x)>
                    <b>{plan_name(l, x)}</b><span>{money(l, price)}</span><small>{plan_line(l, x)}</small>
                </button>
            }
        })
        .collect_view();
    let leads = free
        .iter()
        .map(|m| {
            let (who, on) = (m.name.clone(), m.name == name);
            view! {
                <button type="button" class="war-pick" class:on=on aria-pressed=on.to_string()
                    on:click=move |_| lead.set(Some(who.clone()))>
                    <b>{m.name.clone()}</b>
                    <small>{i18n::trait_name(l, m.trait_)}" · "{signed(pace(m))}</small>
                </button>
            }
        })
        .collect_view();
    Some(
        view! {
            <section class="war">
                <h3>{l.of("How", "Comment")}</h3>
                <div class="war-row">{plans}</div>
                <h3>{l.of("Who leads", "Qui mène")}</h3>
                <div class="war-row leads">{leads}</div>
                <p class="war-verdict" class:minus={f.pace <= 0}>
                    <b>{verdict}</b>" "{l.of("Each week:", "Par semaine :")}" "{signed(f.pace)}
                </p>
                {why(l, f.reasons)}
                <button class="primary" disabled=off(poor || tired)
                    on:click=move |_| order(Order::War { city: id.clone(), plan: how, lead: name.clone() })>
                    {l.of("Send the crew", "Envoyer l'équipe")}" · "{money(l, cost)}" · ⚡"{engine::WAR_HUSTLE}
                </button>
                {(poor || tired).then(|| view! { <p class="war-note">{if poor {
                    l.of("Not enough cash yet.", "Pas encore assez d'argent.")
                } else {
                    l.of("Not enough energy this week.", "Plus assez d'énergie cette semaine.")
                }}</p> })}
            </section>
            {deal}
        }
        .into_any(),
    )
}

/// The one thing the cities have to say right now.
#[derive(Clone, PartialEq)]
pub struct Line {
    city: String,
    name: String,
    count: String,
    percent: i64,
    todo: String,
    alarm: bool,
}

pub fn line(l: Lang, w: &WorldView, m: &PlayerView) -> Option<Line> {
    let (p, t) = (&m.player, table(w));
    if m.situation.is_some() || !p.empire_open() {
        return None;
    }
    let name = |id: &str| w.city(id).map(|c| c.name.clone()).unwrap_or_default();
    if let Some(i) = t.attack() {
        let ready = p.empire.hold(&i.city).is_some_and(|h| h.dug_in);
        let risk = t.risk(p, i);
        return Some(Line {
            city: i.city.clone(),
            name: l
                .of("{city} will be attacked", "{city} va être attaquée")
                .replace("{city}", &name(&i.city)),
            count: format!("{risk}\u{202f}%"),
            percent: risk,
            todo: if ready {
                l.of(
                    "Risk of losing it. The city is ready.",
                    "Risque de la perdre. La ville est prête.",
                )
            } else {
                l.of(
                    "Risk of losing it. Tap to get ready.",
                    "Risque de la perdre. Touche pour te préparer.",
                )
            }
            .into(),
            alarm: true,
        });
    }
    if let Some(x) = &p.empire.war {
        return Some(Line {
            city: x.city.clone(),
            name: l
                .of("Taking {city}", "{city} : à prendre")
                .replace("{city}", &name(&x.city)),
            count: format!("{}/4", x.taken().len()),
            percent: x.front.clamp(0, 100),
            todo: if x.weeks == 0 {
                l.of("Your people are on the road.", "Tes gens sont en route.")
                    .into()
            } else {
                format!(
                    "{} {}",
                    signed(x.swing),
                    l.of(
                        "this week. Tap to go there.",
                        "cette semaine. Touche pour y aller."
                    )
                )
            },
            alarm: x.front < 20,
        });
    }
    // The first war is announced once it can be paid for.
    if p.empire.crowned || !p.empire.holds.is_empty() {
        return None;
    }
    let lead = p.crew.iter().find(|m| !m.hurt)?;
    let f = t.forecast(p, &p.city, Plan::Inside, lead)?;
    (p.cash >= f.cost).then(|| Line {
        city: p.city.clone(),
        name: l
            .of("You can go after {city}", "Tu peux viser {city}")
            .replace("{city}", &name(&p.city)),
        count: l.of("New", "Nouveau").into(),
        percent: 100,
        todo: l
            .of(
                "The whole city. Tap to plan it.",
                "Toute la ville. Touche pour préparer le coup.",
            )
            .into(),
        alarm: false,
    })
}

/// That line above the moves. It takes the place of the near goals.
#[component]
pub fn EmpireBar(
    line: Memo<Option<Line>>,
    inspect: RwSignal<Option<(String, String)>>,
) -> impl IntoView {
    move || {
        let x = line.get()?;
        let city = x.city;
        Some(view! {
            <aside class="almost empire-line" class:close=x.alarm>
                <button type="button" class="almost-main" on:click=move |_| inspect.set(Some(("city".into(), city.clone())))>
                    <span class="almost-name">{x.name}</span>
                    <b class="almost-count">{x.count}</b>
                    <span class="almost-bar" aria-hidden="true"><i style=format!("width: {}%", x.percent)></i></span>
                    <span class="almost-todo">{x.todo}</span>
                </button>
            </aside>
        })
    }
}

/// The player's cities, in the file: what each pays, how firmly it is held.
#[component]
pub fn CityList(
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
    inspect: RwSignal<Option<(String, String)>>,
    dossier: RwSignal<bool>,
) -> impl IntoView {
    move || {
        let l = lang.get();
        let m = me.get().filter(|m| !m.player.empire.holds.is_empty())?;
        let w = world.get()?;
        let t = table(&w);
        let left = t.coast_missing();
        let rows = m
            .player
            .empire
            .holds
            .iter()
            .filter_map(|h| {
                let (id, name) = (h.city.clone(), w.city(&h.city)?.name.clone());
                let trouble =
                    h.grip < GRIP_LOW || h.chief.as_ref().is_none_or(|c| c.loyalty < SHAKY);
                Some(view! {
                    <li>
                        <button type="button" class:trouble=trouble on:click=move |_| {
                            dossier.set(false);
                            inspect.set(Some(("city".into(), id.clone())));
                        }>
                            <b>{name}</b>
                            <span>{format!("{} {}", l.of("grip", "emprise"), h.grip)}</span>
                            <span>{money(l, t.take_of(&m.player, h))}</span>
                        </button>
                    </li>
                })
            })
            .collect_view();
        let coast = if left == 0 {
            l.of(
                "Coast to coast: done.",
                "D'un océan à l'autre : c'est fait.",
            )
            .to_string()
        } else {
            l.of(
                "Coast to coast: {n} to go.",
                "D'un océan à l'autre : encore {n}.",
            )
            .replace(
                "{n}",
                &match left {
                    1 => l.of("1 city", "1 ville").to_string(),
                    n => format!("{n} {}", l.of("cities", "villes")),
                },
            )
        };
        Some(view! {
            <section class="panel cities">
                <h3>{l.of("Your cities", "Tes villes")}" · "{money(l, m.player.empire.take)}" / "{l.of("wk", "sem.")}</h3>
                <ul>{rows}</ul>
                <p>{coast}</p>
            </section>
        })
    }
}
