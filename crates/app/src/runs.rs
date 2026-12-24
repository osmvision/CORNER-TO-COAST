//! Goods runs on the page: the desk where a load is planned, behind the door of a shop, a dock or a
//! garage; one quiet line and a truck on the map while it is on the road; and the moment it asks
//! something, or comes home.

use engine::{
    Landing, Player, RunPlan, RunQuote, SHARE, Stop, TICKS_PER_WEEK, Text, Trouble, YOU, good,
};
use leptos::prelude::*;
use serde_json::json;

use crate::empire::table;
use crate::i18n::{self, Lang, money};
use crate::map3d::fx;
use crate::place::scenery;
use crate::{PlayerView, WorldView};

/// The city whose desk is open, shared with the doors that open it.
#[derive(Clone, Copy)]
pub struct Desk(pub RwSignal<Option<String>>);

/// What the player tells their drivers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunOrder {
    Send(RunPlan),
    /// To a truck in trouble: hold on to everything, or buy a way out.
    Answer(bool),
}

/// Loads up and leaves. `plan` is a JSON `RunPlan`, one of those the engine offers.
#[server]
pub async fn send_run(id: String, plan: String) -> Result<PlayerView, ServerFnError> {
    let id = crate::auth::ssr::player_id(id).await?;
    let plan: RunPlan =
        serde_json::from_str(&plan).map_err(|_| ServerFnError::new("unknown run"))?;
    crate::play(&id, |w| {
        w.send_run(&id, &plan)?;
        crate::view_for(w, &id)
    })
    .await
}

#[server]
pub async fn answer_run(id: String, hold: bool) -> Result<PlayerView, ServerFnError> {
    let id = crate::auth::ssr::player_id(id).await?;
    crate::play(&id, |w| {
        w.answer_run(&id, hold)?;
        crate::view_for(w, &id)
    })
    .await
}

pub async fn order(id: String, what: RunOrder) -> Result<PlayerView, ServerFnError> {
    match what {
        RunOrder::Send(plan) => {
            send_run(id, serde_json::to_string(&plan).unwrap_or_default()).await
        }
        RunOrder::Answer(hold) => answer_run(id, hold).await,
    }
}

fn weeks(l: Lang, ticks: u64) -> String {
    match ticks.div_ceil(TICKS_PER_WEEK).max(1) {
        1 => l.of("1 week", "1 semaine").into(),
        n => format!("{n} {}", l.of("weeks", "semaines")),
    }
}

fn load_name(l: Lang, id: &str) -> String {
    good(id).map_or_else(String::new, |g| l.pick(&g.load).to_string())
}

fn good_name(l: Lang, id: &str) -> String {
    good(id).map_or_else(String::new, |g| l.pick(&g.name).to_string())
}

fn city_name(w: &WorldView, id: &str) -> String {
    w.city(id).map(|c| c.name.clone()).unwrap_or_default()
}

/// What people say about a price about to move.
fn rumour(l: Lang, w: &WorldView, p: &Player) -> Option<String> {
    let r = p.runs.rumour.as_ref().filter(|r| r.until > w.tick)?;
    let soon = r.from > w.tick;
    let line = match (r.up, soon) {
        (true, true) => l.of(
            "Rumour: {city} runs out of {good} in {n}. They will pay more.",
            "Rumeur : {city} va manquer de {good} dans {n}. Ils paieront plus cher.",
        ),
        (true, false) => l.of(
            "{city} has run out of {good}. They pay more, for {n} more.",
            "{city} n'a plus de {good}. Ils paient plus cher, encore {n}.",
        ),
        (false, true) => l.of(
            "Rumour: a whole train of {good} gets to {city} in {n}. Prices will drop.",
            "Rumeur : un train entier de {good} arrive à {city} dans {n}. Les prix vont chuter.",
        ),
        (false, false) => l.of(
            "{city} is full of {good}. They pay less, for {n} more.",
            "{city} déborde de {good}. Ils paient moins, encore {n}.",
        ),
    };
    let left = if soon {
        r.from - w.tick
    } else {
        r.until - w.tick
    };
    Some(
        line.replace("{city}", &city_name(w, &r.city))
            .replace("{good}", &load_name(l, &r.good))
            .replace("{n}", &weeks(l, left)),
    )
}

/// The button behind a door a load can leave from. It closes the scene and opens the desk.
pub fn door(
    l: Lang,
    w: &WorldView,
    m: &PlayerView,
    city: &str,
    place: RwSignal<Option<String>>,
) -> Option<AnyView> {
    let p = &m.player;
    if !p.can_load(city) || p.in_prison() {
        return None;
    }
    let desk = use_context::<Desk>()?.0;
    let away = p.runs.road.is_some();
    let best = table(w).runs(p, city).into_iter().next();
    let off = away || best.is_none() || m.situation.is_some() || m.first_night;
    let line = if away {
        l.of(
            "Your last load is still on the road.",
            "Ton dernier chargement est encore sur la route.",
        )
        .to_string()
    } else if best.is_none() {
        l.of(
            "Nobody loads on credit. Come back with more cash.",
            "Personne ne charge à crédit. Reviens avec plus d'argent.",
        )
        .to_string()
    } else {
        rumour(l, w, p).unwrap_or_else(|| {
            l.of(
                "Buy cheap here, sell it in another city.",
                "Acheter ici pas cher, revendre dans une autre ville.",
            )
            .to_string()
        })
    };
    let city = city.to_owned();
    Some(
        view! {
            <button type="button" class="street-move run-door" disabled=off on:click=move |_| {
                place.set(None);
                desk.set(Some(city.clone()));
            }>
                <b>{l.of("Load a truck", "Charger un camion")}</b>
                <em>{best.filter(|_| !off).map(|q| format!("+{}", money(l, q.profit())))}</em>
                <small>{line}</small>
            </button>
        }
        .into_any(),
    )
}

/// What the player has touched at the desk. The rest follows what makes sense.
#[derive(Clone, Debug, Default, PartialEq)]
struct Picks {
    good: Option<String>,
    to: Option<String>,
    quiet: Option<bool>,
    driver: Option<Option<String>>,
}

impl Picks {
    /// The best run that respects every choice made so far.
    fn choose<'a>(&self, all: &'a [RunQuote]) -> Option<&'a RunQuote> {
        let good = |q: &RunQuote| self.good.as_ref().is_none_or(|x| *x == q.plan.good);
        let to = |q: &RunQuote| self.to.as_ref().is_none_or(|x| *x == q.plan.to);
        let quiet = |q: &RunQuote| self.quiet.is_none_or(|x| x == q.plan.quiet);
        let driver = |q: &RunQuote| self.driver.as_ref().is_none_or(|x| *x == q.plan.driver);
        (all.iter()
            .find(|q| good(q) && to(q) && quiet(q) && driver(q)))
        .or_else(|| all.iter().find(|q| good(q) && to(q)))
        .or_else(|| all.first())
    }
}

/// One of a few things to pick, big enough for a thumb.
fn chip(
    on: bool,
    name: String,
    figure: String,
    hint: String,
    pick: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        <button type="button" class="run-pick" class:on=on aria-pressed=on.to_string() on:click=move |_| pick()>
            <b>{name}</b>
            <span>{figure}</span>
            <small>{hint}</small>
        </button>
    }
}

/// The first quote for each value of a column, best first.
fn firsts<'a, K: PartialEq>(
    all: impl Iterator<Item = &'a RunQuote>,
    key: impl Fn(&RunQuote) -> K,
) -> Vec<&'a RunQuote> {
    let mut out: Vec<&RunQuote> = Vec::new();
    for q in all {
        if !out.iter().any(|o| key(o) == key(q)) {
            out.push(q);
        }
    }
    out
}

fn trouble_word(l: Lang, risk: u8) -> &'static str {
    match risk {
        0..=20 => l.of("quiet road", "route calme"),
        21..=32 => l.of("some trouble", "un peu chaud"),
        _ => l.of("rough road", "route dangereuse"),
    }
}

#[allow(clippy::too_many_arguments)]
fn desk_card(
    l: Lang,
    w: &WorldView,
    m: &PlayerView,
    from: &str,
    picks: RwSignal<Picks>,
    desk: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
    on_run: Callback<RunOrder>,
) -> AnyView {
    let (p, t) = (&m.player, table(w));
    let all = t.runs(p, from);
    let chosen = picks.with(|x| x.choose(&all).cloned());
    let block = t.run_block(p, chosen.as_ref());
    let year = w.date.year;
    let plus = |q: &RunQuote| format!("+{}", money(l, q.profit()));

    let body = chosen.map(|q| {
        let plan = q.plan.clone();
        let what = firsts(all.iter(), |q| q.plan.good.clone())
            .into_iter()
            .map(|o| {
                let id = o.plan.good.clone();
                let g = good(&id);
                let hint = match g.map(|g| (g.cheap_in(from), g.mood(year))) {
                    Some((_, 108..)) => l.of("in fashion", "à la mode"),
                    Some((_, ..=92)) => l.of("out of fashion", "passé de mode"),
                    Some((true, _)) => l.of("cheap here", "pas cher ici"),
                    _ => l.of("full price here", "plein tarif ici"),
                };
                chip(
                    id == plan.good,
                    good_name(l, &id),
                    plus(o),
                    hint.into(),
                    move || {
                        picks.set(Picks {
                            good: Some(id.clone()),
                            ..Picks::default()
                        })
                    },
                )
            })
            .collect_view();

        let days = |n: u64| format!("{n} {}", l.of("days", "jours"));
        let same_good = || all.iter().filter(|o| o.plan.good == plan.good);
        let place = firsts(same_good(), |q| q.plan.to.clone())
            .into_iter()
            .map(|o| {
                let to = o.plan.to.clone();
                let hint = match w.city(&to) {
                    _ if o.fed => l.of("just had some, ", "déjà servie, "),
                    Some(c) if c.owner == YOU => l.of("yours, pays more, ", "à toi, paie plus, "),
                    _ => "",
                };
                let id = plan.good.clone();
                chip(
                    to == plan.to,
                    city_name(w, &to),
                    plus(o),
                    format!("{hint}{} · {} {}\u{202f}%", days(o.days), l.of("trouble", "ennuis"), o.risk),
                    move || {
                        picks.set(Picks {
                            good: Some(id.clone()),
                            to: Some(to.clone()),
                            ..Picks::default()
                        })
                    },
                )
            })
            .collect_view();

        let same_city = || same_good().filter(|o| o.plan.to == plan.to);
        let roads = [false, true]
            .into_iter()
            .filter_map(|quiet| {
                let o = same_city().find(|o| {
                    o.plan.quiet == quiet && (o.plan.driver == plan.driver)
                })?;
                let name = if quiet {
                    l.of("The long way", "Le détour")
                } else {
                    l.of("Straight there", "Tout droit")
                };
                Some(chip(
                    quiet == plan.quiet,
                    name.into(),
                    days(o.days),
                    format!("{}\u{202f}% · {}", o.risk, trouble_word(l, o.risk)),
                    move || picks.update(|x| x.quiet = Some(quiet)),
                ))
            })
            .collect_view();
        let (good_now, to_now) = (plan.good.clone(), plan.to.clone());
        let drivers = same_city()
            .filter(|o| o.plan.quiet == plan.quiet)
            .map(|o| {
                let who = o.plan.driver.clone();
                let trait_ = (who.as_ref())
                    .and_then(|n| p.crew.iter().find(|c| c.name == *n))
                    .map(|c| i18n::trait_name(l, c.trait_));
                let (good, to, quiet) = (good_now.clone(), to_now.clone(), plan.quiet);
                chip(
                    who == plan.driver,
                    who.clone().unwrap_or_else(|| l.of("You", "Toi").into()),
                    format!("{}\u{202f}%", o.risk),
                    format!("{} ⚡{}", trait_.map_or(String::new(), |t| format!("{t} ·")), o.energy),
                    move || {
                        picks.set(Picks {
                            good: Some(good.clone()),
                            to: Some(to.clone()),
                            quiet: Some(quiet),
                            driver: Some(who.clone()),
                        })
                    },
                )
            })
            .collect_view();

        let rough = q.rough.as_ref().map(|c| {
            let who = w.city(c).map_or_else(String::new, |c| w.power_name(l, &c.owner));
            l.of("The hot spot: {city}, {who}.", "Le point chaud : {city}, {who}.")
                .replace("{city}", &city_name(w, c))
                .replace("{who}", &who)
        });
        let road = q
            .path
            .iter()
            .map(|c| city_name(w, c))
            .collect::<Vec<_>>()
            .join(" › ");
        let boxes = l
            .of("{n} boxes", "{n} cartons")
            .replace("{n}", &q.boxes.to_string());
        let off = block.is_some() || m.situation.is_some();
        let send = q.plan.clone();
        view! {
            <h3>{l.of("What", "Quoi")}</h3>
            <div class="run-row">{what}</div>
            <h3>{l.of("Where to", "Où")}</h3>
            <div class="run-row list">{place}</div>
            <h3>{l.of("Which road", "Par où")}</h3>
            <div class="run-row two">{roads}</div>
            <h3>{l.of("Who drives", "Qui conduit")}</h3>
            <div class="run-row">{drivers}</div>
            <p class="run-road"><b>{road}</b>{rough.map(|r| view! { <span>{r}</span> })}<span>{l.of("At worst the load is lost and the driver gets hurt.", "Au pire, le chargement est perdu et le conducteur est blessé.")}</span></p>
            <div class="run-send">
                <dl>
                    <div><dt>{l.of("You pay", "Tu paies")}</dt><dd>{money(l, q.cost)}</dd></div>
                    <div><dt>{l.of("Sells for about", "Se vend environ")}</dt><dd>{money(l, q.sale)}</dd></div>
                    <div><dt>{l.of("Trouble", "Ennuis")}</dt><dd class:hot={q.risk > 32}>{q.risk}"\u{202f}%"</dd></div>
                </dl>
                {block.as_ref().map(|b| view! { <p class="street-block">{l.pick(&p.says(b)).to_string()}</p> })}
                <button type="button" class="primary" disabled=move || off || busy.get() on:click=move |_| {
                    desk.set(None);
                    on_run.run(RunOrder::Send(send.clone()));
                }>
                    {l.of("Send it", "Envoyer")}" · "{boxes}" · ⚡"{q.energy}
                </button>
            </div>
        }
    });
    let empty = all.is_empty().then(|| {
        t.run_block(p, None)
            .map(|b| view! { <p class="street-block">{l.pick(&b).to_string()}</p> })
    });
    let art = if p.depots(from) > 0 { "docks" } else { "store" };
    view! {
        <div class="scene run-desk">
            {scenery(art, "#c8201a")}
            <section class="scene-card run-card" aria-labelledby="run-title" role="dialog" aria-modal="true">
                <header>
                    <div>
                        <p class="scene-kicker">{city_name(w, from)}</p>
                        <h2 id="run-title">{l.of("Load a truck", "Charger un camion")}</h2>
                    </div>
                    <button type="button" class="scene-out" on:click=move |_| desk.set(None)>{l.of("Close", "Fermer")}</button>
                </header>
                {rumour(l, w, p).map(|r| view! { <p class="run-word">{r}</p> })}
                {body}
                {empty}
            </section>
        </div>
    }
    .into_any()
}

/// What the player sees through the windscreen.
#[derive(Clone, Copy, PartialEq)]
enum Sight {
    Stop(Trouble),
    Sold,
    Lost,
}

/// The road at night, with what the truck has run into, drawn flat in ink.
fn road_art(s: Sight) -> AnyView {
    let truck = |x: i32| {
        view! {
            <g transform=format!("translate({x} 470)")>
                <rect x="0" y="0" width="330" height="190" fill="#d8d2c2"/>
                <rect x="0" y="120" width="330" height="22" fill="#c8201a"/>
                <path d="M338 50 h90 l52 66 v74 h-142 z" fill="#c8201a"/>
                <path d="M356 66 h64 l34 46 h-98 z" fill="#7fb2c8"/>
                {[70, 260, 400].map(|w| view! { <circle cx=w cy="196" r="34" fill="#0f0e0d"/><circle cx=w cy="196" r="14" fill="#b8b2a4"/> }).collect_view()}
            </g>
        }
    };
    let seen = match s {
        Sight::Stop(Trouble::Roadblock) => view! {
            {truck(330)}
            <path d="M810 610 L1600 470 L1600 760 Z" fill="#ffe9c8" opacity="0.1"/>
            {[880, 1200].map(|x| view! {
                <g transform=format!("translate({x} 540)")>
                    <path d="M0 110 v-46 l58 -12 l42 -46 h104 l46 46 l50 12 v46 z" fill="#f6f1e3"/>
                    <path d="M76 52 l32 -34 h42 v34 z M160 18 h38 l28 34 h-66 z" fill="#0f0e0d"/>
                    <circle cx="66" cy="112" r="27" fill="#0f0e0d"/><circle cx="238" cy="112" r="27" fill="#0f0e0d"/>
                    <rect x="112" y="-14" width="38" height="18" fill="#e0261d"/><rect x="152" y="-14" width="38" height="18" fill="#2a6bff"/>
                    <circle class="run-blink" cx="131" cy="-8" r="120" fill="#e0261d" opacity="0.4"/>
                    <circle class="run-blink late" cx="171" cy="-8" r="120" fill="#2a6bff" opacity="0.4"/>
                </g>
            }).collect_view()}
        }
        .into_any(),
        Sight::Stop(Trouble::Tail) => view! {
            {truck(780)}
            <path d="M700 600 L1100 520 L1100 740 Z" fill="#ffe9c8" opacity="0.35"/>
            <g transform="translate(330 520)">
                <path d="M0 130 v-60 l70 -16 l56 -56 h130 l64 56 l64 18 v58 z" fill="#050505"/>
                <path d="M96 50 l42 -40 h50 v40 z M200 10 h48 l42 40 h-90 z" fill="#3a322c"/>
                {[122, 160, 222, 252].map(|x| view! { <circle cx=x cy="34" r="12" fill="#050505"/> }).collect_view()}
                <circle cx="80" cy="132" r="32" fill="#1a1714"/><circle cx="300" cy="132" r="32" fill="#1a1714"/>
                <circle cx="378" cy="86" r="14" fill="#fff3c8"/><circle class="run-blink" cx="378" cy="86" r="60" fill="#fff3c8" opacity="0.35"/>
            </g>
        }
        .into_any(),
        Sight::Stop(Trouble::Breakdown) => view! {
            <rect x="700" y="330" width="820" height="330" fill="#3b2a35"/>
            <rect x="700" y="310" width="820" height="26" fill="#5a4150"/>
            {(0..5).map(|i| view! { <g><rect x={800 + i * 146} y="420" width="66" height="180" fill="#1a1217"/><rect x={874 + i * 146} y="440" width="46" height="70" fill={if i == 3 { "#ffcf7a" } else { "#0f0b0e" }}/></g> }).collect_view()}
            <rect x="600" y="110" width="16" height="550" fill="#0f0e0d"/>
            <rect x="470" y="110" width="260" height="100" fill="#0f0e0d" stroke="#ff3fa4" stroke-width="6"/>
            <text x="484" y="182" font-size="62" font-weight="900" fill="#ff3fa4" font-family="Georgia, serif">"MOTEL"</text>
            {truck(330)}
            {(0..4).map(|i| view! { <circle cx={800 + i * 22} cy={440 - i * 66} r={26 + i * 14} fill="#d8d2c2" opacity={0.42 - i as f64 * 0.09}/> }).collect_view()}
        }
        .into_any(),
        Sight::Sold => view! {
            <circle cx="800" cy="650" r="520" fill="#ffcf7a" opacity="0.2"/>
            <circle cx="800" cy="650" r="320" fill="#ffcf7a" opacity="0.25"/>
            {truck(560)}
        }
        .into_any(),
        Sight::Lost => view! {
            {(0..7).map(|i| view! { <rect x={300 + i * 150} y={600 + (i * 47) % 70} width="74" height="58" fill="#8a6a3f" transform={format!("rotate({} {} 630)", (i * 37) % 60 - 30, 337 + i * 150)}/> }).collect_view()}
            <path d="M200 690 q240 -40 520 6 M260 730 q300 -30 640 4" stroke="#050505" stroke-width="16" fill="none"/>
        }
        .into_any(),
    };
    view! {
        <svg class="scene-art" viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
            <rect width="1600" height="900" fill="#151a2a"/>
            <circle cx="1260" cy="150" r="60" fill="#f6f1e3" opacity="0.8"/>
            <path d="M0 520 L220 400 L460 500 L760 360 L1080 490 L1320 400 L1600 500 V680 H0 Z" fill="#0d111d"/>
            {seen}
            <rect y="686" width="1600" height="214" fill="#24211f"/>
            {(0..8).map(|i| view! { <rect x={i * 220 + 40} y="780" width="120" height="12" fill="#e8b330"/> }).collect_view()}
        </svg>
    }
    .into_any()
}

/// Every word of a stop: its name, what is happening, and the two ways out of it.
struct Words {
    title: &'static str,
    line: &'static str,
    hold: (&'static str, &'static str),
    share: (&'static str, &'static str),
}

fn words(l: Lang, kind: Trouble) -> Words {
    match kind {
        Trouble::Roadblock => Words {
            title: l.of("Roadblock", "Barrage"),
            line: l.of(
                "Two police cars across the road, just before {city}.",
                "Deux voitures de police en travers de la route, juste avant {city}.",
            ),
            hold: (
                l.of("Drive up and smile", "Avancer avec le sourire"),
                l.of(
                    "They wave the truck through, or they keep it all.",
                    "Ils laissent passer le camion, ou ils gardent tout.",
                ),
            ),
            share: (
                l.of("Leave them half", "Leur laisser la moitié"),
                l.of(
                    "They find it by the road and look away.",
                    "Ils la trouvent au bord de la route et regardent ailleurs.",
                ),
            ),
        },
        Trouble::Tail => Words {
            title: l.of("Somebody is following", "Quelqu'un suit le camion"),
            line: l.of(
                "The same car in the mirror since {city}. Four heads in it.",
                "La même voiture dans le rétro depuis {city}. Quatre têtes dedans.",
            ),
            hold: (
                l.of("Lose them", "Les semer"),
                l.of(
                    "Or they take the truck, and {who} gets hurt.",
                    "Sinon ils prennent le camion, et ça finit mal pour {who}.",
                ),
            ),
            share: (
                l.of("Throw them half", "Leur jeter la moitié"),
                l.of(
                    "They stop to pick it up. The rest gets through.",
                    "Ils s'arrêtent pour ramasser. Le reste passe.",
                ),
            ),
        },
        Trouble::Breakdown => Words {
            title: l.of("Broken down", "En panne"),
            line: l.of(
                "Smoke from the hood, a motel near {city}, and no light in the lot.",
                "De la fumée sous le capot, un motel près de {city}, et un parking sans lumière.",
            ),
            hold: (
                l.of("Sleep there, fix it at dawn", "Dormir là, réparer à l'aube"),
                l.of(
                    "If somebody looks in the back tonight, it is all gone.",
                    "Si quelqu'un regarde à l'arrière cette nuit, tout disparaît.",
                ),
            ),
            share: (
                l.of(
                    "Pay the tow truck with half",
                    "Payer la dépanneuse avec la moitié",
                ),
                l.of(
                    "He asks nothing. The rest gets through.",
                    "Il ne demande rien. Le reste passe.",
                ),
            ),
        },
    }
}

fn stop_card(
    l: Lang,
    w: &WorldView,
    p: &Player,
    stop: &Stop,
    busy: RwSignal<bool>,
    on_run: Callback<RunOrder>,
) -> Option<AnyView> {
    let h = p.runs.road.as_ref()?;
    let who = (h.plan.driver.clone()).unwrap_or_else(|| l.of("you", "toi").into());
    let say = |s: &str| {
        s.replace("{city}", &city_name(w, &stop.at))
            .replace("{who}", &who)
    };
    let x = words(l, stop.kind);
    let hold_line = if h.plan.driver.is_none() {
        say(x.hold.1).replace("you gets", "you get")
    } else {
        say(x.hold.1)
    };
    let left = h.sale * SHARE / 100;
    Some(
        view! {
            <div class="scene run-moment">
                {road_art(Sight::Stop(stop.kind))}
                <section class="scene-card run-card" aria-labelledby="run-stop" role="dialog" aria-modal="true">
                    <p class="scene-kicker">{format!("{} › {}", good_name(l, &h.plan.good), city_name(w, &h.plan.to))}</p>
                    <h2 id="run-stop">{x.title}</h2>
                    <p class="scene-line">{say(x.line)}</p>
                    <button type="button" class="street-move" disabled=move || busy.get() on:click=move |_| on_run.run(RunOrder::Answer(true))>
                        <b>{x.hold.0}</b>
                        <em>{stop.chance}"\u{202f}%"</em>
                        <small>{hold_line}</small>
                        <span>{money(l, h.sale)}</span>
                    </button>
                    <button type="button" class="street-move" disabled=move || busy.get() on:click=move |_| on_run.run(RunOrder::Answer(false))>
                        <b>{x.share.0}</b>
                        <em>{l.of("Sure", "Sûr")}</em>
                        <small>{x.share.1}</small>
                        <span>{money(l, left)}</span>
                    </button>
                    <p class="run-paid">{l.of("You paid {n} for this load.", "Tu as payé {n} ce chargement.").replace("{n}", &money(l, h.cost))}</p>
                </section>
            </div>
        }
        .into_any(),
    )
}

fn landing_card(
    l: Lang,
    w: &WorldView,
    m: &PlayerView,
    x: &Landing,
    fresh: RwSignal<Option<Landing>>,
    desk: RwSignal<Option<String>>,
) -> AnyView {
    let gain = x.sold - x.cost;
    let sign = if gain < 0 { "\u{2212}" } else { "+" };
    let from = x.from.clone();
    // The next load is one tap away, where the last one left from.
    let again = m.player.can_load(&from) && !table(w).runs(&m.player, &from).is_empty();
    let line: &Text = &x.text;
    view! {
        <div class="scene run-moment" on:click=move |_| fresh.set(None)>
            {road_art(if x.sold == 0 { Sight::Lost } else { Sight::Sold })}
            <section class="scene-card run-card" aria-labelledby="run-end" role="dialog" aria-modal="true">
                <p class="scene-kicker">{format!("{} › {}", good_name(l, &x.good), city_name(w, &x.to))}</p>
                <h2 id="run-end" class="run-gain" class:lost={gain < 0}>{format!("{sign}{}", money(l, gain.abs()))}</h2>
                <p class="scene-line">{l.pick(line).to_string()}</p>
                <p class="run-paid">{l.of("Paid {a}, sold {b}.", "Payé {a}, vendu {b}.").replace("{a}", &money(l, x.cost)).replace("{b}", &money(l, x.sold))}</p>
                <div class="run-next">
                    <button type="button" class="primary">{l.of("Go on", "Continuer")}</button>
                    {again.then(|| view! {
                        <button type="button" on:click=move |_| desk.set(Some(from.clone()))>{l.of("Load again", "Recharger")}</button>
                    })}
                </div>
            </section>
        </div>
    }
    .into_any()
}

/// The truck on the map: its road, and how far along it is. Empty when there is none.
fn truck_json(p: &Player, tick: u64) -> String {
    let Some(h) = &p.runs.road else {
        return String::new();
    };
    let whole = h.due.saturating_sub(h.left).max(1);
    let gone = tick.saturating_sub(h.left).min(whole);
    let at = if h.stop.is_some() {
        50
    } else {
        gone * 100 / whole
    };
    json!({ "path": h.path, "at": at }).to_string()
}

/// One line over the moves while a load is on the road. Nothing otherwise.
#[component]
pub fn RunLine(
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    move || {
        let l = lang.get();
        let line = me.with(|m| {
            let m = m.as_ref()?;
            let h = m.player.runs.road.as_ref()?;
            let to = world.with(|w| w.as_ref().map(|w| city_name(w, &h.plan.to)))?;
            let left = h.due.saturating_sub(m.tick);
            let when = if h.stop.is_some() {
                l.of("stopped on the way", "à l'arrêt en chemin")
            } else if left <= TICKS_PER_WEEK - m.tick % TICKS_PER_WEEK {
                l.of("there this week", "arrivée cette semaine")
            } else {
                l.of("there next week", "arrivée la semaine prochaine")
            };
            Some(format!("{} › {to}, {when}", good_name(l, &h.plan.good)))
        })?;
        Some(view! {
            <p class="run-line">
                <svg viewBox="0 0 24 16" aria-hidden="true"><path d="M0 1h14v11H0zM15 4h5l4 4v4h-9zM4 10a3 3 0 1 1 0 6a3 3 0 0 1 0-6zM18 10a3 3 0 1 1 0 6a3 3 0 0 1 0-6z"/></svg>
                <span>{line}</span>
            </p>
        })
    }
}

/// The desk, the truck on the map, and the moments of a run. `wait` holds the moments back while
/// something else is being shown.
#[component]
pub fn Runs(
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
    mounted: RwSignal<bool>,
    busy: RwSignal<bool>,
    wait: Signal<bool>,
    on_run: Callback<RunOrder>,
) -> impl IntoView {
    let desk = expect_context::<Desk>().0;
    let picks = RwSignal::new(Picks::default());
    Effect::new(move |_| {
        if desk.with(Option::is_some) {
            picks.set(Picks::default());
        }
    });
    let truck = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()
                .map_or_else(String::new, |m| truck_json(&m.player, m.tick))
        })
    });
    Effect::new(move |_| {
        if mounted.get() {
            fx::set_truck(&truck.get());
        }
    });

    // A load that landed since the last look gets its moment, once.
    let fresh = RwSignal::new(None::<Landing>);
    let last = Memo::new(move |_| {
        me.with(|m| (m.as_ref()).map(|m| (m.player.runs.done, m.player.id.clone())))
    });
    Effect::new(move |was: Option<Option<(u32, String)>>| {
        let now = last.get();
        if let (Some(Some((had, who))), Some((n, id))) = (was, &now)
            && who == *id
            && *n > had
        {
            fresh.set(me.with_untracked(|m| m.as_ref().and_then(|m| m.player.runs.last.clone())));
        }
        now
    });
    // The page is quiet: nothing to answer, nothing being read.
    let quiet = Memo::new(move |_| {
        !wait.get()
            && me.with(|m| {
                m.as_ref().is_some_and(|m| {
                    m.situation.is_none()
                        && m.ending.is_none()
                        && m.player.life.promotion.is_none()
                        && m.player.life.succession.is_none()
                })
            })
    });
    move || {
        let l = lang.get();
        let w = world.get()?;
        if let Some(from) = desk.get() {
            return me.with(|m| {
                m.as_ref()
                    .map(|m| desk_card(l, &w, m, &from, picks, desk, busy, on_run))
            });
        }
        if !quiet.get() {
            return None;
        }
        me.with(|m| {
            let m = m.as_ref()?;
            let stop = m.player.runs.road.as_ref().and_then(|h| h.stop.clone());
            if let Some(stop) = stop {
                return stop_card(l, &w, &m.player, &stop, busy, on_run);
            }
            fresh.get().map(|x| landing_card(l, &w, m, &x, fresh, desk))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{CrewMember, Stage, Trait, World};

    const ID: &str = "runs-test-0001";

    fn world() -> World {
        let mut w = engine::starting_world(4).unwrap();
        w.join(ID, "Rosa", "", "cleveland").unwrap();
        let p = &mut w.players[0];
        p.situation = None;
        p.life.stage = Stage::Boss;
        p.cash = 4_000;
        p.hustle = 6;
        p.crew = vec![CrewMember {
            name: "Lulu Reyes".into(),
            trait_: Trait::Driver,
            loyalty: 60,
            hurt: false,
        }];
        w
    }

    fn html(w: &World, l: Lang, draw: impl Fn(Lang, &WorldView, &PlayerView) -> AnyView) -> String {
        Owner::new().with(|| {
            let m = crate::view_for(w, ID).unwrap();
            draw(l, &crate::view_of(w), &m).to_html()
        })
    }

    fn desk(w: &World, l: Lang, picks: Picks) -> String {
        html(w, l, move |l, w, m| {
            let (picks, none) = (RwSignal::new(picks.clone()), RwSignal::new(None));
            let busy = RwSignal::new(false);
            desk_card(
                l,
                w,
                m,
                "cleveland",
                picks,
                none,
                busy,
                Callback::new(|_| ()),
            )
        })
    }

    fn stop(w: &World, l: Lang) -> String {
        html(w, l, |l, w, m| {
            let stop = m.player.runs.road.as_ref().unwrap().stop.clone().unwrap();
            let busy = RwSignal::new(false);
            stop_card(l, w, &m.player, &stop, busy, Callback::new(|_| ())).unwrap()
        })
    }

    /// A page is ready to read: no blank left to fill, no marker for him or her.
    fn clean(page: &str) {
        for bad in ["{", "[|", "\u{2014}"] {
            assert!(!page.contains(bad), "{bad} in {page}");
        }
    }

    #[test]
    fn the_desk_opens_on_a_sensible_run() {
        let w = world();
        let view = crate::view_of(&w);
        let best = table(&view).runs(&w.players[0], "cleveland").remove(0);
        for l in [Lang::En, Lang::Fr] {
            let page = desk(&w, l, Picks::default());
            clean(&page);
            assert!(page.contains(&money(l, best.cost)) && page.contains(&money(l, best.sale)));
            assert_eq!(page.matches("aria-pressed=\"true\"").count(), 4, "{page}");
        }
    }

    #[test]
    fn every_choice_is_kept_and_the_rest_follows() {
        let w = world();
        let all = w.table().runs(&w.players[0], "cleveland");
        for q in &all {
            let picks = Picks {
                good: Some(q.plan.good.clone()),
                to: Some(q.plan.to.clone()),
                quiet: Some(q.plan.quiet),
                driver: Some(q.plan.driver.clone()),
            };
            assert_eq!(picks.choose(&all), Some(q));
            let only = Picks {
                good: Some(q.plan.good.clone()),
                ..Picks::default()
            };
            assert_eq!(only.choose(&all).unwrap().plan.good, q.plan.good);
        }
    }

    #[test]
    fn a_stopped_truck_says_what_is_at_stake() {
        let mut w = world();
        let plan = w.table().runs(&w.players[0], "cleveland").remove(0).plan;
        w.send_run(ID, &plan).unwrap();
        let h = w.players[0].runs.road.as_mut().unwrap();
        for kind in [Trouble::Roadblock, Trouble::Tail, Trouble::Breakdown] {
            h.stop = Some(Stop {
                kind,
                at: "buffalo".into(),
                chance: 61,
            });
            let sale = h.sale;
            let w = World {
                players: vec![engine::Player {
                    runs: engine::Runs {
                        road: Some(h.clone()),
                        ..Default::default()
                    },
                    ..world().players.remove(0)
                }],
                ..world()
            };
            for l in [Lang::En, Lang::Fr] {
                let page = stop(&w, l);
                clean(&page);
                assert!(page.contains("61") && page.contains(&money(l, sale)));
                assert!(page.contains(&money(l, sale * SHARE / 100)));
            }
        }
    }

    #[test]
    fn the_truck_on_the_map_follows_the_road() {
        let mut w = world();
        assert_eq!(truck_json(&w.players[0], w.tick), "");
        let plan = w.table().runs(&w.players[0], "cleveland").remove(0).plan;
        w.send_run(ID, &plan).unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&truck_json(&w.players[0], w.tick)).unwrap();
        assert_eq!((&v["path"][0], &v["at"]), (&json!("cleveland"), &json!(0)));
        let due = w.players[0].runs.road.as_ref().unwrap().due;
        assert!(truck_json(&w.players[0], due).contains("100"));
    }
}
