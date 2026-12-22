use engine::{Act, Spend, ThreatKind};
use leptos::prelude::*;

use crate::i18n::{self, Key, Lang, t};
use crate::map3d::{place_label, rivals};
use crate::{Logo, PlayerView, WorldView, cast};

fn acts(place: &str) -> &'static [Act] {
    match place {
        "stoop" => &[Act::Dice, Act::TakeCorner],
        "store" => &[Act::Recruit, Act::LayLow],
        "suds" => &[Act::Collect],
        "precinct" => &[Act::LayLow],
        _ => &[],
    }
}

fn line(place: &str) -> Key {
    match place {
        "stoop" => Key::StoopLine,
        "store" => Key::StoreLine,
        "suds" => Key::SudsLine,
        "precinct" => Key::PrecinctLine,
        "club" => Key::ClubLine,
        _ => Key::RivalLine,
    }
}

/// The room itself, drawn flat in ink; `accent` is the gang's colour where one owns the room.
fn backdrop(place: &str, accent: &str) -> AnyView {
    let art = match place {
        "stoop" => view! {
            <rect x="980" y="120" width="520" height="700" fill="#2a2420"/>
            <rect x="1110" y="250" width="200" height="330" fill="#0f0e0d"/>
            <rect x="1150" y="290" width="120" height="110" fill="#ffcf7a" opacity="0.55"/>
            {(0..6).map(|i| view! { <rect x={900 - i * 30} y={580 + i * 48} width={680 + i * 60} height="48" fill={if i % 2 == 0 { "#3a322c" } else { "#332b26" }}/> }).collect_view()}
            <path d="M900 580 L720 870 M1580 580 L1760 870" stroke="#f6f1e3" stroke-width="6" opacity="0.5"/>
            <circle cx="420" cy="180" r="150" fill="#ffb760" opacity="0.18"/>
            <rect x="412" y="180" width="16" height="700" fill="#0f0e0d"/>
        }
        .into_any(),
        "store" => view! {
            {(0..4).map(|i| view! { <rect x="80" y={140 + i * 120} width="1440" height="16" fill="#3a322c"/> }).collect_view()}
            {(0..40).map(|i| view! { <rect x={100 + (i % 20) * 70} y={92 + (i / 20) * 120} width="44" height="48" fill={["#e0261d", "#e8b330", "#f6f1e3", "#7fb2a8"][i % 4]} opacity="0.75"/> }).collect_view()}
            <rect x="0" y="640" width="1600" height="260" fill="#2a2420"/>
            <rect x="0" y="620" width="1600" height="26" fill="#4a3f36"/>
            <rect x="1180" y="520" width="220" height="110" fill="#1a1714"/>
            <text x="1220" y="460" font-size="72" font-weight="900" fill="#e0261d" font-family="Georgia, serif">"OPEN"</text>
        }
        .into_any(),
        "suds" => view! {
            <rect x="0" y="560" width="1600" height="340" fill="#2a2420"/>
            {(0..6).map(|i| view! {
                <g>
                    <rect x={90 + i * 240} y="300" width="200" height="260" rx="12" fill="#d8d2c2"/>
                    <circle cx={190 + i * 240} cy="440" r="70" fill="#1a1714"/>
                    <circle cx={190 + i * 240} cy="440" r="52" fill="#7fd8ff" opacity={if i == 3 { "0.15" } else { "0.45" }}/>
                    <text x={110 + i * 240} y="345" font-size="30" font-weight="900" fill="#1a1714">{format!("#{}", i + 1)}</text>
                </g>
            }).collect_view()}
            <rect x="0" y="90" width="1600" height="40" fill="#e8b330" opacity="0.25"/>
        }
        .into_any(),
        "precinct" => view! {
            <rect x="0" y="0" width="1600" height="900" fill="#151a22"/>
            {(0..14).map(|i| view! { <rect x="0" y={60 + i * 58} width="1600" height="22" fill="#0b0d11" opacity="0.8"/> }).collect_view()}
            <rect x="200" y="600" width="1200" height="300" fill="#2a2420"/>
            <rect x="200" y="580" width="1200" height="28" fill="#4a3f36"/>
            <circle cx="420" cy="520" r="160" fill="#ffe9c8" opacity="0.12"/>
            <rect x="380" y="500" width="80" height="80" fill="#1a1714"/>
            <circle cx="1400" cy="140" r="90" fill="#2a6bff" opacity="0.35"/>
        }
        .into_any(),
        _ => view! {
            <rect x="0" y="620" width="1600" height="280" fill="#1a1714"/>
            <path d="M120 620 Q120 360 420 360 L760 360 Q1060 360 1060 620 Z" fill="#3b1f1c"/>
            <path d="M180 620 Q180 420 420 420 L760 420 Q1000 420 1000 620 Z" fill="#5a2a26"/>
            <rect x="1160" y="200" width="360" height="420" fill="#120f0d"/>
            {(0..5).map(|i| view! { <rect x={1180 + i * 66} y="250" width="40" height="90" rx="10" fill="#e8b330" opacity="0.5"/> }).collect_view()}
            <circle cx="590" cy="200" r="130" fill=accent.to_string() opacity="0.35"/>
            <circle cx="590" cy="200" r="70" fill=accent.to_string() opacity="0.6"/>
        }
        .into_any(),
    };
    view! {
        <svg class="scene-art" viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
            <rect width="1600" height="900" fill="#0f0e0d"/>
            {art}
        </svg>
    }
    .into_any()
}

#[component]
pub fn PlaceScene(
    place: RwSignal<Option<String>>,
    city: RwSignal<Option<String>>,
    world: Signal<Option<WorldView>>,
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    on_act: Callback<Act>,
    on_spend: Callback<(Spend, String)>,
) -> impl IntoView {
    move || {
        let id = place.get()?;
        let city_id = city.get()?;
        let w = world.get()?;
        let c = w.city(&city_id)?.clone();
        let owner = w.power(&c.owner)?.clone();
        let rival = rivals(&w, &city_id).first().map(|p| (*p).clone());
        let gang = if id == "rival" {
            rival.clone()?
        } else {
            owner.clone()
        };
        let l = lang.get();
        let title = place_label(&w, &city_id, &id, l);
        let text = t(l, line(&id))
            .replace("{boss}", &gang.boss)
            .replace("{city}", &c.name)
            .replace("{power}", l.pick(&gang.name));
        let mine = me.with(|m| m.as_ref().is_some_and(|m| m.player.city == city_id));
        let crew_face = me.with(|m| m.as_ref().and_then(|m| cast::crew_face(&m.player.crew)));
        let face = match id.as_str() {
            "store" => Some("pops"),
            "precinct" => Some("brody"),
            "rival" => Some("soldier"),
            "club" => None,
            "suds" => Some(crew_face.unwrap_or("deacon")),
            _ => Some(crew_face.unwrap_or("you")),
        };
        let gang_room = id == "club" || id == "rival";
        let accent = gang.ink.clone();

        let moves: Vec<String> = w
            .intents
            .iter()
            .filter(|i| i.city == city_id)
            .filter_map(|i| {
                let who = w.power(&i.power)?;
                Some(
                    t(l, Key::MovingIn)
                        .replace("{power}", l.pick(&who.name))
                        .replace("{city}", &c.name)
                        .replace("{n}", &i.due.saturating_sub(w.tick).max(1).to_string()),
                )
            })
            .collect();
        let quiet = t(l, Key::NoMoves).replace("{city}", &c.name);

        let precinct = (id == "precinct").then(|| {
            let (heat, threat) = me.with(|m| {
                m.as_ref()
                    .filter(|m| m.player.city == city_id)
                    .map(|m| (m.player.heat, m.player.threat))
                    .unwrap_or((c.heat, None))
            });
            let warning = threat.map(|th| {
                t(
                    l,
                    match th.kind {
                        ThreatKind::Raid => Key::ThreatRaid,
                        ThreatKind::Rivals => Key::ThreatRivals,
                    },
                )
                .replace("{n}", &th.due.saturating_sub(w.tick).max(1).to_string())
                .replace("{power}", l.pick(&owner.name))
                .replace("{boss}", &owner.boss)
                .replace("{city}", &c.name)
            });
            view! {
                <div class="scene-heat">
                    <span>{t(l, Key::Heat)}</span>
                    <b style=format!("--heat: {}%", heat.min(100))><i></i></b>
                    <em>{heat}</em>
                </div>
                {warning.map(|w| view! { <p class="threat"><b>"!"</b>{w}</p> })}
            }
        });

        let gang_card = gang_room.then(|| {
            view! {
                <div class="scene-gang">
                    <Logo id=gang.id.clone() size=72/>
                    <div>
                        <b>{l.pick(&gang.name).to_string()}</b>
                        <span>{gang.boss.clone()}</span>
                        <small>{l.pick(&gang.style).to_string()}</small>
                    </div>
                </div>
                <ul class="scene-word">
                    {if moves.is_empty() {
                        view! { <li class="quiet">{quiet.clone()}</li> }.into_any()
                    } else {
                        moves.iter().map(|m| view! { <li>{m.clone()}</li> }).collect_view().into_any()
                    }}
                </ul>
            }
        });

        // What money buys here: a lawyer at the precinct, a doctor through Pops.
        let spend = match id.as_str() {
            "precinct" => Some((
                Spend::Lawyer,
                l.of("Hire a lawyer", "Prendre un avocat"),
                l.of("Sol Brenner makes the raid warrant go away.", "Sol Brenner fait disparaître le mandat de perquisition."),
            )),
            "store" => Some((
                Spend::Doctor,
                l.of("Call the doctor", "Appeler le médecin"),
                l.of("Doc Abernathy patches up you and your crew.", "Doc Abernathy vous soigne, toi et ton équipe."),
            )),
            _ => None,
        }
        .filter(|_| mine)
        .and_then(|(what, name, hint)| {
            let (cost, cash, busy) = me.with(|m| {
                m.as_ref().map(|m| {
                    (m.player.spend_cost(what, ""), m.player.cash, m.situation.is_some())
                })
            })?;
            let cost = cost?;
            Some(view! {
                <div class="scene-acts">
                    <button disabled=cash < cost || busy on:click=move |_| on_spend.run((what, String::new()))>
                        <b>{name}</b>
                        <small>{hint}</small>
                        <span class="price">{i18n::money(l, cost)}</span>
                    </button>
                </div>
            })
        });

        let list = acts(&id);
        let buttons = (!list.is_empty()).then(|| {
            if !mine {
                return view! { <p class="scene-note">{t(l, Key::NotYourCity)}</p> }.into_any();
            }
            view! {
                <div class="scene-acts">
                    {list.iter().copied().map(|act| {
                        let cost = act.cost();
                        let off = move || me.with(|m| m.as_ref().is_none_or(|m| {
                            m.first_night || m.situation.is_some() || m.player.hustle < cost
                                || (act == Act::Collect && m.player.corners == 0)
                        }));
                        view! {
                            <button disabled=off on:click=move |_| on_act.run(act)>
                                <b>{i18n::act_name(l, act)}</b>
                                <small>{i18n::act_hint(l, act)}</small>
                                <span class="cost">{(0..cost).map(|_| view! { <i></i> }).collect_view()}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
            }
            .into_any()
        });

        Some(view! {
            <div class="scene" class:gang=gang_room style=format!("--accent: {accent}")>
                {backdrop(&id, &accent)}
                <div class="scene-slash"></div>
                {match face.and_then(cast::find).and_then(|m| m.src()) {
                    Some(src) => view! { <img class="scene-face" src=src alt=""/> }.into_any(),
                    None => view! { <img class="scene-face scene-logo" src=format!("/logos/{}.svg", gang.id) alt=""/> }.into_any(),
                }}
                <section class="scene-card" aria-labelledby="scene-title" role="dialog" aria-modal="true">
                    <p class="scene-kicker">{c.name.clone()}</p>
                    <h2 id="scene-title">{title}</h2>
                    <p class="scene-line">{text}</p>
                    {precinct}
                    {gang_card}
                    {spend}
                    {buttons}
                    <button class="scene-out" on:click=move |_| place.set(None)>{t(l, Key::StepOutside)}</button>
                </section>
            </div>
        })
    }
}
