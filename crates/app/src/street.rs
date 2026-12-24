//! Inside a city: the four places its gang lives on, the boss's room, and, at home, Pops's shop
//! and the precinct. What stands there, who holds it, and what the player can do about it.

use engine::{Approach, BOSS_ROOM, Door, Order, Player, StreetOdds, Text, Trade, YOU};
use leptos::prelude::*;
use serde::Serialize;

use crate::crew::{Live, Pick, team_row};
use crate::empire::table;
use crate::i18n::{Key, Lang, money, t};
use crate::map3d::fx;
use crate::place::scenery;
use crate::{Logo, PlayerView, WorldView};

/// A place on the street, for the map and for the bar.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    pub id: String,
    pub label: String,
    kind: &'static str,
    icon: &'static str,
    /// `you`, `gang`, or empty for the shop and the law.
    holder: &'static str,
}

fn icon(kind: &str) -> &'static str {
    match kind {
        "bar" => {
            "M4 5h11v2h3a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3h-3v3H4zM15 9v5h2.5a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1z"
        }
        "garage" => {
            "M21 6.500a5.500 5.500 0 0 1-7.400 5.200L6.300 19a2.300 2.300 0 0 1-3.300-3.300l7.300-7.300A5.500 5.500 0 0 1 17.500 3.200l-3 3 .6 2.700 2.700.6 3-3z"
        }
        "numbers" => {
            "M4 4h16v16H4zM7 7v3h3V7zM14 7v3h3V7zM10.500 10.500v3h3v-3zM7 14v3h3v-3zM14 14v3h3v-3z"
        }
        "docks" => "M3 6h18v12H3zM5 8v8h2V8zM9 8v8h2V8zM13 8v8h2V8zM17 8v8h2V8z",
        "gym" => "M2 9h2V7h3v4h10V7h3v2h2v6h-2v2h-3v-4H7v4H4v-2H2z",
        "pawn" => {
            "M12 3a3.500 3.500 0 1 1 0 7a3.500 3.500 0 0 1 0-7zM6.500 12a3.500 3.500 0 1 1 0 7a3.500 3.500 0 0 1 0-7zM17.500 12a3.500 3.500 0 1 1 0 7a3.500 3.500 0 0 1 0-7z"
        }
        "wash" => {
            "M4 2h16v20H4zM12 8a6 6 0 1 0 0 12a6 6 0 0 0 0-12zM12 11a3 3 0 1 1 0 6a3 3 0 0 1 0-6zM6 4v2h4V4z"
        }
        "club" => "M9 4l11-2v13.500a3 3 0 1 1-2-2.800V7l-7 1.300v9.200a3 3 0 1 1-2-2.800z",
        "store" => "M3 4h18l1 6a3 3 0 0 1-2 2v8H4v-8a3 3 0 0 1-2-2zM7 13v5h4v-5zM13 13v3h4v-3z",
        "precinct" => "M12 2l3 4 5-1-1 5 3 3-5 2-1 5-4-3-4 3-1-5-5-2 3-3-1-5 5 1z",
        _ => "M3 7l5 4 4-7 4 7 5-4-2 11H5z",
    }
}

/// What stands in a city, and who holds it.
pub fn places(w: &WorldView, m: Option<&PlayerView>, city: &str, l: Lang) -> Vec<Place> {
    let gang = w.gang(city);
    let ruled = w.city(city).is_some_and(|c| c.owner == YOU);
    let mine = |slot: u8| ruled || m.is_some_and(|m| m.player.has_spot(city, slot));
    let holder = |slot: u8| if mine(slot) { "you" } else { "gang" };
    let mut out: Vec<Place> = (engine::spots(city).iter().enumerate())
        .map(|(i, s)| Place {
            id: format!("s{i}"),
            label: s.1.clone(),
            kind: s.0.id(),
            icon: icon(s.0.id()),
            holder: holder(i as u8),
        })
        .collect();
    out.push(Place {
        id: "boss".into(),
        label: gang.map_or_else(String::new, |g| l.pick(&engine::boss_room(g)).to_string()),
        kind: "boss",
        icon: icon("boss"),
        holder: holder(BOSS_ROOM),
    });
    if m.is_some_and(|m| m.player.city == city) {
        for (id, name) in [("store", Key::PlaceStore), ("precinct", Key::PlacePrecinct)] {
            out.push(Place {
                id: id.into(),
                label: t(l, name).into(),
                kind: id,
                icon: icon(id),
                holder: "",
            });
        }
    }
    out
}

pub fn places_json(w: &WorldView, m: Option<&PlayerView>, city: &str, l: Lang) -> String {
    serde_json::to_string(&places(w, m, city, l)).unwrap_or_default()
}

/// The slot behind a place's id on the map.
fn slot_of(id: &str) -> Option<u8> {
    match id {
        "boss" => Some(BOSS_ROOM),
        _ => id.strip_prefix('s')?.parse().ok(),
    }
}

/// One sentence: what there is to do in this city now.
fn hint(l: Lang, w: &WorldView, p: &Player, city: &str) -> String {
    let tb = table(w);
    if let Some(h) = p.empire.hold(city) {
        return l
            .of(
                "Your city. It pays {n} a week. Put money in a place to get more out of it.",
                "Ta ville. Elle paie {n} par semaine. Mets de l'argent dans une affaire pour en tirer plus.",
            )
            .replace("{n}", &money(l, tb.take_of(p, h)));
    }
    if let Some(war) = p.empire.war.as_ref().filter(|x| x.city == city) {
        if war.front >= 100 {
            return l
                .of(
                    "The boss is gone. The city is yours at the end of the week.",
                    "Le boss est parti. La ville est à toi en fin de semaine.",
                )
                .into();
        }
        let left = 2u8.saturating_sub(war.hits);
        let what = match war.taken().len() {
            4 => l
                .of(
                    "All four are yours. Only the boss's room is left.",
                    "Les quatre sont à toi. Il ne reste que l'arrière-salle du boss.",
                )
                .to_string(),
            0 => l
                .of(
                    "Your people are in town. Take their first place.",
                    "Tes gens sont en ville. Prends une première affaire.",
                )
                .to_string(),
            n => l
                .of(
                    "{n} of their 4 places are yours. Pick the next one.",
                    "Tu tiens {n} de leurs 4 affaires. Choisis la suivante.",
                )
                .replace("{n}", &n.to_string()),
        };
        let hits = match left {
            0 => l.of(
                "No hit left this week.",
                "Plus de coup possible cette semaine.",
            ),
            1 => l.of("1 hit left this week.", "Encore 1 coup cette semaine."),
            _ => l.of("2 hits left this week.", "Encore 2 coups cette semaine."),
        };
        return format!("{what} {hits}");
    }
    let odds: Vec<StreetOdds> = (0..BOSS_ROOM)
        .filter_map(|s| door_odds(tb, p, &format!("{city}#{s}"), Approach::Force))
        .collect();
    if odds.iter().any(|o| o.block.is_none()) {
        let whole = p.empire_open() && tb.targets(p).iter().any(|c| c.id == city);
        return if whole {
            l.of(
                "Rob a place, or take the whole city from them.",
                "Braque une affaire, ou prends-leur toute la ville.",
            )
        } else {
            l.of(
                "Pick a place to rob. They all keep cash.",
                "Choisis une affaire à braquer. Il y a du liquide partout.",
            )
        }
        .into();
    }
    (odds.into_iter().find_map(|o| o.block))
        .map(|b| l.pick(&b).to_string())
        .unwrap_or_default()
}

/// The bar over a city: its name, its gang, one sentence, and every place under the thumb.
#[component]
pub fn DiveBar(
    dive: RwSignal<Option<String>>,
    place: RwSignal<Option<String>>,
    world: Signal<Option<WorldView>>,
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    move || {
        let id = dive.get()?;
        let w = world.get()?;
        let c = w.city(&id)?.clone();
        let ruler = w.power(&c.owner)?.clone();
        let l = lang.get();
        let (list, line) = me.with(|m| {
            (
                places(&w, m.as_ref(), &id, l),
                m.as_ref().map(|m| hint(l, &w, &m.player, &id)),
            )
        });
        let gang = w.gang(&id).map_or("", |g| &*g.ink).to_owned();
        let row = list
            .into_iter()
            .map(|p| {
                let to = p.id.clone();
                let who = match p.holder {
                    "you" => l.of(", yours", ", à toi"),
                    "gang" => l.of(", theirs", ", à eux"),
                    _ => "",
                };
                view! {
                    <button type="button" class=format!("street-door {}", p.holder) title=p.label.clone()
                        aria-label=format!("{}{who}", p.label) on:click=move |_| place.set(Some(to.clone()))>
                        <svg viewBox="0 0 24 24" aria-hidden="true"><path d=p.icon/></svg>
                    </button>
                }
            })
            .collect_view();
        Some(view! {
            <div class="divebar" style=format!("--gang: {gang}")>
                <div class="dive-head">
                    <button class="dive-back" on:click=move |_| fx::leave_city()>{t(l, Key::BackToMap)}</button>
                    <Logo id=ruler.id.clone() size=36/>
                    <div class="dive-title">
                        <b>{c.name.clone()}</b>
                        <span>{l.pick(&ruler.name).to_string()}</span>
                    </div>
                </div>
                {line.map(|x| view! { <p class="dive-line" aria-live="polite">{x}</p> })}
                <nav class="street-doors">{row}</nav>
            </div>
        })
    }
}

/// Who stands behind the counter: always the same person in the same place.
pub fn keeper(city: &str, slot: u8) -> (&'static str, &'static str) {
    const PEOPLE: [(&str, &str); 14] = [
        ("p-dana", "Lorraine"),
        ("p-daniel", "Vic"),
        ("p-daria", "Irina"),
        ("p-glasses", "Walt"),
        ("p-helen", "Mrs. Ames"),
        ("p-larin", "Gus"),
        ("p-katrin", "Hilde"),
        ("p-dana", "Bev"),
        ("p-daniel", "Teddy"),
        ("p-daria", "Marisol"),
        ("p-glasses", "Irv"),
        ("p-helen", "Nora"),
        ("p-larin", "Mack"),
        ("p-katrin", "Greta"),
    ];
    let n = (city.bytes()).fold(7usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize));
    // Four in a row are four different faces.
    PEOPLE[(n % PEOPLE.len() + slot as usize) % PEOPLE.len()]
}

fn approach_name(l: Lang, a: Approach, boss: bool) -> &'static str {
    match (a, boss) {
        (Approach::Force, false) => l.of("Kick the door in", "Enfoncer la porte"),
        (Approach::Force, true) => l.of("Go up and get him", "Monter le chercher"),
        (Approach::Pay, false) => l.of("Buy the keys", "Acheter les clés"),
        (Approach::Pay, true) => l.of("Pay his guards to leave", "Payer ses gardes pour partir"),
        (Approach::Talk, false) => l.of("Turn the manager", "Retourner le gérant"),
        (Approach::Talk, true) => l.of("Tell him it is over", "Lui dire que c'est fini"),
    }
}

fn approach_line(l: Lang, a: Approach) -> &'static str {
    match a {
        Approach::Force => l.of(
            "Loud. Somebody can get hurt.",
            "Bruyant. Quelqu'un peut être blessé.",
        ),
        Approach::Pay => l.of(
            "Quiet. If it fails, half the money stays.",
            "Discret. En cas d'échec, la moitié de l'argent reste.",
        ),
        Approach::Talk => l.of(
            "Free. It takes a name, or a smart mouth.",
            "Gratuit. Il faut un nom, ou quelqu'un de malin.",
        ),
    }
}

/// What stands in the way at a place whoever goes: as if anybody at all had been picked.
fn door_odds(tb: engine::Table, p: &Player, id: &str, a: Approach) -> Option<StreetOdds> {
    let any: Vec<&engine::CrewMember> = p.crew.iter().filter(|m| m.up()).take(1).collect();
    tb.street_odds_with(p, id, a, &any)
}

/// The scene behind the door of one of the gang's places.
#[allow(clippy::too_many_arguments)]
fn spot_scene(
    l: Lang,
    w: &WorldView,
    m: &PlayerView,
    live: impl Fn(&str, Approach) -> Live,
    pick: Pick,
    city: &str,
    slot: u8,
    place: RwSignal<Option<String>>,
    inspect: RwSignal<Option<(String, String)>>,
    on_take: Callback<(String, Approach)>,
    on_order: Callback<Order>,
) -> Option<AnyView> {
    let (p, tb) = (&m.player, table(w));
    let c = w.city(city)?.clone();
    let gang = w.gang(city)?.clone();
    let id = format!("{city}#{slot}");
    let boss = slot == BOSS_ROOM;
    let trade: Option<Trade> = engine::spots(city).get(slot as usize).map(|s| s.0);
    let kind = trade.map_or("boss", Trade::id);
    let title = l.pick(&engine::spot_name(&id, Some(&gang))?).to_string();
    let odds = door_odds(tb, p, &id, Approach::Force)?;
    let yours = odds.door == Door::Yours;
    let (face, name) = keeper(city, slot);
    let locked = m.situation.is_some() || m.first_night;
    pick.open(p, &id);
    let force = live(&id, Approach::Force);

    let sign = trade.map_or_else(
        || l.of("The boss's room", "Chez le boss").to_string(),
        |x| l.pick(&x.name()).to_string(),
    );
    let line = match trade {
        Some(x) if !yours => l.pick(&x.line()).to_string(),
        Some(_) => l
            .of(
                "{name} still runs the counter. The envelope just goes to another address now: yours.",
                "{name} tient toujours le comptoir. L'enveloppe part juste à une autre adresse : la tienne.",
            )
            .replace("{name}", name),
        None if yours => l
            .of(
                "You kept the chair. You changed the locks, the carpet and everybody at the door.",
                "Tu as gardé le fauteuil. Tu as changé les serrures, la moquette, et tout le monde à la porte.",
            )
            .into(),
        None => l
            .of(
                "{boss} eats here every night, back to the wall, facing the door.",
                "{boss} mange ici tous les soirs, dos au mur, face à la porte.",
            )
            .replace("{boss}", &gang.boss),
    };
    let grown = (p.empire.hold(city)).is_some_and(|h| h.grown.contains(&slot));
    let perk = trade.map(|x| {
        let what: Text = x.perk();
        view! {
            <p class="street-perk">
                <b>{if yours { l.of("You get", "Tu y gagnes") } else { l.of("If it was yours", "Si c'était à toi") }}</b>
                {l.pick(&what).to_string()}{grown.then_some(" ×2")}
            </p>
        }
    });

    let moves = match odds.door {
        Door::Yours => {
            let cost = tb.grow_cost(p, city, slot);
            cost.map(|cost| {
                let city = city.to_owned();
                view! {
                    <button type="button" class="street-move" disabled=locked || p.cash < cost
                        on:click=move |_| on_order.run(Order::Grow { city: city.clone(), slot })>
                        <b>{l.of("Put money in it", "Y mettre de l'argent")}</b>
                        <em>"×2"</em>
                        <small>{l.of("Twice the effect, for good.", "Deux fois plus d'effet, pour toujours.")}</small>
                        <span>{money(l, cost)}</span>
                    </button>
                }
            })
            .into_any()
        }
        Door::Rob => {
            let id = id.clone();
            let off = move || locked || force.blocked();
            // The faces stay up when all that is wrong is that nobody was picked.
            let team = (!boss && odds.block.is_none()).then(|| team_row(l, p, &id, pick, force));
            let whole = p.empire.war.is_none()
                && p.empire_open()
                && tb.targets(p).iter().any(|c| c.id == city);
            let to = city.to_owned();
            view! {
                {team}
                {(!boss).then(|| view! {
                    <button type="button" class="street-move" disabled=off on:click=move |_| {
                        place.set(None);
                        on_take.run((id.clone(), Approach::Force));
                    }>
                        <b>{l.of("Rob it", "Braquer")}</b>
                        <em>{move || force.chance()}"\u{202f}%"</em>
                        <small>{l.of("In, out, gone. They may find out who did it.", "Entrer, sortir, filer. Ils peuvent finir par savoir qui c'était.")}</small>
                        <span>{l.of("{a} to {b}", "{a} à {b}").replace("{a}", &money(l, odds.loot.0)).replace("{b}", &money(l, odds.loot.1))}" · ⚡"{engine::HIT_COST}</span>
                    </button>
                })}
                {odds.block.as_ref().filter(|_| !boss || !whole).map(|b| view! { <p class="street-block">{l.pick(b).to_string()}</p> })}
                {whole.then(|| view! {
                    <button type="button" class="street-move city" disabled=locked on:click=move |_| {
                        place.set(None);
                        fx::leave_city();
                        inspect.set(Some(("city".into(), to.clone())));
                    }>
                        <b>{l.of("Take the whole city", "Prendre toute la ville")}</b>
                        <small>{l.of("Send your people. Then these places fall one by one.", "Envoie tes gens. Ensuite, ces affaires tombent une par une.")}</small>
                    </button>
                })}
            }
            .into_any()
        }
        Door::Take => {
            let all: Vec<(Approach, StreetOdds)> = [Approach::Force, Approach::Pay, Approach::Talk]
                .into_iter()
                .filter_map(|a| Some((a, door_odds(tb, p, &id, a)?)))
                .collect();
            // What stops every way in is said once.
            let first = all.first().and_then(|(_, o)| o.block.clone());
            let shared = first.filter(|b| all.iter().all(|(_, o)| o.block.as_ref() == Some(b)));
            let rows = all
                .into_iter()
                .map(|(a, o)| {
                    let id = id.clone();
                    let now = live(&id, a);
                    let own = o.block.clone().filter(|_| shared.is_none());
                    let cost = if o.cash > 0 {
                        format!("{} · ⚡{}", money(l, o.cash), engine::HIT_COST)
                    } else {
                        format!("⚡{}", engine::HIT_COST)
                    };
                    view! {
                        <button type="button" class="street-move" disabled=move || locked || now.blocked()
                            on:click=move |_| {
                                place.set(None);
                                on_take.run((id.clone(), a));
                            }>
                            <b>{approach_name(l, a, boss)}</b>
                            <em>{move || now.chance()}"\u{202f}%"</em>
                            <small>{move || match &own {
                                Some(b) => l.pick(b).to_string(),
                                None if a == Approach::Talk => now.why(),
                                None => approach_line(l, a).to_string(),
                            }}</small>
                            <span>{cost}</span>
                        </button>
                    }
                })
                .collect_view();
            let team = odds
                .block
                .is_none()
                .then(|| team_row(l, p, &id, pick, force));
            view! {
                {team}
                {shared.clone().map(|b| view! { <p class="street-block">{l.pick(&b).to_string()}</p> })}
                {rows}
            }
            .into_any()
        }
    };

    let owner = if yours {
        l.of("Yours", "À toi").to_string()
    } else {
        l.pick(&gang.name).to_string()
    };
    let logo = if yours {
        YOU.to_string()
    } else {
        gang.id.clone()
    };
    let accent = if yours {
        "#c8201a".to_string()
    } else {
        gang.ink.clone()
    };
    Some(
        view! {
            <div class="scene gang" style=format!("--accent: {accent}")>
                {scenery(kind, &accent)}
                <div class="scene-slash"></div>
                {if boss {
                    view! { <img class="scene-face scene-logo" src=format!("/logos/{logo}.svg") alt=""/> }.into_any()
                } else {
                    view! { <img class="scene-face" src=format!("/cast/{face}.webp") alt=""/> }.into_any()
                }}
                <section class="scene-card street-card" aria-labelledby="scene-title" role="dialog" aria-modal="true">
                    <p class="scene-kicker">{format!("{} · {sign}", c.name)}</p>
                    <h2 id="scene-title">{title}</h2>
                    <p class="street-owner" class:yours=yours><Logo id=logo.clone() size=28/><b>{owner}</b></p>
                    <p class="scene-line">{line}</p>
                    {perk}
                    {p.is_depot(&id).then(|| crate::runs::door(l, w, m, city, place))}
                    {moves}
                    <button class="scene-out" on:click=move |_| place.set(None)>{t(l, Key::StepOutside)}</button>
                </section>
            </div>
        }
        .into_any(),
    )
}

#[component]
pub fn SpotScene(
    place: RwSignal<Option<String>>,
    city: RwSignal<Option<String>>,
    world: Signal<Option<WorldView>>,
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    inspect: RwSignal<Option<(String, String)>>,
    team: Pick,
    on_take: Callback<(String, Approach)>,
    on_order: Callback<Order>,
) -> impl IntoView {
    move || {
        let Some(at) = place.get() else {
            team.leave();
            return None;
        };
        let slot = slot_of(&at)?;
        let (city, w) = (city.get()?, world.get()?);
        me.with(|m| {
            spot_scene(
                lang.get(),
                &w,
                m.as_ref()?,
                |id, a| Live::new(lang.get(), team, world, me, id, a),
                team,
                &city,
                slot,
                place,
                inspect,
                on_take,
                on_order,
            )
        })
    }
}
