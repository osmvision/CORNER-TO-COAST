//! The inspector for a city or a state picked on the American map: who holds it, why it matters,
//! what is changing, and what the player can do. A bottom sheet on a phone, a column on a wide
//! screen, the same layout as the neighbourhood sheet.

use leptos::prelude::*;

use crate::i18n::{Key, Lang, money, t};
use crate::map3d::{PROBE_HEAT, RouteKind, city_routes};
use crate::shapes::STATES;
use crate::{PlayerView, WorldView};

fn heat_line(l: Lang, heat: u8) -> &'static str {
    if heat >= PROBE_HEAT {
        l.of(
            "The Law has a file open here: an investigation.",
            "La police a ouvert un dossier ici : une enquête.",
        )
    } else if heat >= 15 {
        l.of("The police are watching.", "La police surveille.")
    } else {
        l.of(
            "Quiet. The police look elsewhere.",
            "Calme. La police regarde ailleurs.",
        )
    }
}

#[component]
pub fn PlaceInspector(
    target: RwSignal<Option<(String, String)>>,
    world: Signal<Option<WorldView>>,
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    on_enter: Callback<String>,
    busy: RwSignal<bool>,
    on_order: Callback<engine::Order>,
) -> impl IntoView {
    let close = move |_| target.set(None);
    let plan = RwSignal::new(engine::Plan::Force);
    let lead = RwSignal::new(None);
    // Another city, another choice of who goes.
    Effect::new(move |_| {
        target.track();
        lead.set(None);
    });
    move || {
        let (kind, id) = target.get()?;
        let w = world.get()?;
        let l = lang.get();
        let home = me.with(|m| m.as_ref().map(|m| m.player.city.clone()));
        let moving = |city: &str| -> Vec<String> {
            w.intents
                .iter()
                .filter(|i| i.city == city)
                .filter_map(|i| {
                    let who = w.power(&i.power)?;
                    Some(
                        t(l, Key::MovingIn)
                            .replace("{power}", l.pick(&who.name))
                            .replace("{city}", &w.city(&i.city)?.name)
                            .replace("{n}", &i.due.saturating_sub(w.tick).max(1).to_string()),
                    )
                })
                .map(|s| l.contract(s))
                .collect()
        };
        let (title, sub, body) = if kind == "city" {
            let c = w.city(&id)?.clone();
            let p = w.power(&c.owner)?.clone();
            let state = STATES
                .iter()
                .find(|s| s.abbr == c.state)
                .map_or("", |s| s.name);
            let (routes, port) = city_routes(&c.id);
            let roads: Vec<&str> = routes
                .iter()
                .filter(|r| r.kind == RouteKind::Road)
                .map(|r| r.name)
                .collect();
            let rails: Vec<&str> = routes
                .iter()
                .filter(|r| r.kind == RouteKind::Rail)
                .map(|r| r.name)
                .collect();
            let mut why = vec![
                l.of(
                    "Takes in {n} a week for whoever holds it.",
                    "Rapporte {n} par semaine à qui la tient.",
                )
                .replace("{n}", &money(l, c.income)),
            ];
            if !roads.is_empty() {
                why.push(format!(
                    "{} {}",
                    l.of("Highways:", "Autoroutes :"),
                    roads.join(", ")
                ));
            }
            if !rails.is_empty() {
                why.push(format!("{} {}", l.of("Rail:", "Rail :"), rails.join(", ")));
            }
            if port {
                why.push(
                    l.of(
                        "A port: goods come in by water.",
                        "Un port : la marchandise arrive par l'eau.",
                    )
                    .into(),
                );
            }
            let mut changing = moving(&c.id);
            changing.push(heat_line(l, c.heat).into());
            let mine = home.as_deref() == Some(c.id.as_str());
            let city_id = c.id.clone();
            let enter = move |_| {
                target.set(None);
                on_enter.run(city_id.clone());
            };
            let desk = me
                .get()
                .and_then(|m| crate::empire::desk(l, &w, &m, &c.id, plan, lead, busy, on_order));
            let body = view! {
                {desk}
                <section>
                    <h3>{l.of("Why it matters", "Pourquoi ça compte")}</h3>
                    <ul>{why.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}</ul>
                </section>
                <section>
                    <h3>{l.of("What is changing", "Ce qui bouge")}</h3>
                    <ul>{changing.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}</ul>
                </section>
                <section>
                    {mine.then(|| view! { <p class="inspect-mine">{l.of("Your corner is here.", "Ton coin est ici.")}</p> })}
                    <button class="enter-city" on:click=enter>{t(l, Key::EnterCity).replace("{city}", &c.name)}</button>
                </section>
            }
            .into_any();
            (
                c.name.clone(),
                format!(
                    "{state} · {} {}",
                    l.of("held by", "tenue par"),
                    if c.owner == engine::YOU {
                        l.of("you", "toi")
                    } else {
                        l.pick(&p.name)
                    }
                ),
                body,
            )
        } else {
            let s = STATES.iter().find(|s| s.abbr == id)?;
            let p = w.state_power(&id)?.clone();
            let cities: Vec<(String, String, i64)> = w
                .cities
                .iter()
                .filter(|c| c.state == id)
                .map(|c| (c.id.clone(), c.name.clone(), c.income))
                .collect();
            let changing: Vec<String> = cities.iter().flat_map(|(cid, _, _)| moving(cid)).collect();
            let quiet = changing.is_empty();
            let body = view! {
                <section>
                    <h3>{l.of("Cities", "Villes")}</h3>
                    {if cities.is_empty() {
                        view! { <p>{l.of("No city in play here yet.", "Aucune ville en jeu ici pour l'instant.")}</p> }.into_any()
                    } else {
                        view! {
                            <ul class="inspect-cities">
                                {cities.into_iter().map(|(cid, name, income)| {
                                    let pick = cid.clone();
                                    view! {
                                        <li>
                                            <button on:click=move |_| target.set(Some(("city".into(), pick.clone())))>
                                                <b>{name}</b>
                                                <span>{format!("{} / {}", money(l, income), l.of("week", "sem."))}</span>
                                            </button>
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        }.into_any()
                    }}
                </section>
                <section>
                    <h3>{l.of("What is changing", "Ce qui bouge")}</h3>
                    {if quiet {
                        view! { <p>{l.of("No move announced here.", "Aucune attaque annoncée ici.")}</p> }.into_any()
                    } else {
                        view! { <ul>{changing.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}</ul> }.into_any()
                    }}
                </section>
            }
            .into_any();
            (
                s.name.to_string(),
                format!("{} {}", l.of("Held by", "Tenu par"), l.pick(&p.name)),
                body,
            )
        };
        let label = title.clone();
        Some(view! {
            <div class="sheet-scrim" on:click=close></div>
            <aside class="corner-sheet inspect-sheet" role="dialog" aria-modal="true" aria-label=label>
                <header>
                    <div>
                        <h2>{title}</h2>
                        <p>{sub}</p>
                    </div>
                    <button class="sheet-close" aria-label=l.of("Close", "Fermer") on:click=close>"×"</button>
                </header>
                <div class="sheet-body">{body}</div>
            </aside>
        })
    }
}
