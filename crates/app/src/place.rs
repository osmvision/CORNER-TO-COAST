//! The shop and the precinct of the player's own city, and the rooms drawn behind every scene.

use engine::{Act, Spend, ThreatKind};
use leptos::prelude::*;

use crate::i18n::{self, Key, Lang, t};
use crate::law::{CaseWall, Reply};
use crate::{PlayerView, WorldView, cast};

/// The room itself, drawn flat in ink; `accent` is the gang's colour where one owns the room.
pub fn scenery(place: &str, accent: &str) -> AnyView {
    let art = match place {
        "store" => view! {
            {(0..4).map(|i| view! { <rect x="80" y={140 + i * 120} width="1440" height="16" fill="#3a322c"/> }).collect_view()}
            {(0..40).map(|i| view! { <rect x={100 + (i % 20) * 70} y={92 + (i / 20) * 120} width="44" height="48" fill={["#e0261d", "#e8b330", "#f6f1e3", "#7fb2a8"][i % 4]} opacity="0.75"/> }).collect_view()}
            <rect x="0" y="640" width="1600" height="260" fill="#2a2420"/>
            <rect x="0" y="620" width="1600" height="26" fill="#4a3f36"/>
            <rect x="1180" y="520" width="220" height="110" fill="#1a1714"/>
            <text x="1220" y="460" font-size="72" font-weight="900" fill="#e0261d" font-family="Georgia, serif">"OPEN"</text>
        }
        .into_any(),
        "wash" => view! {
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
        "bar" => view! {
            <rect width="1600" height="900" fill="#1d1210"/>
            {(0..3).map(|r| view! { <rect x="60" y={150 + r * 130} width="1000" height="14" fill="#5a3320"/> }).collect_view()}
            {(0..39).map(|i| view! { <rect x={84 + (i % 13) * 76} y={84 + (i / 13) * 130} width="26" height="66" rx="8" fill={["#7a9a4a", "#c9862e", "#8f2a20", "#e8d9a8"][i % 4]} opacity="0.85"/> }).collect_view()}
            <rect x="0" y="600" width="1600" height="300" fill="#3a2015"/>
            <rect x="0" y="580" width="1600" height="30" fill="#7a4526"/>
            {(0..5).map(|i| view! { <g><rect x={150 + i * 250} y="0" width="6" height="110" fill="#0f0e0d"/><path d={format!("M{} 110 h110 l-24 -40 h-62 z", 98 + i * 250)} fill="#2f7a4a"/><circle cx={153 + i * 250} cy="130" r="70" fill="#ffcf7a" opacity="0.18"/></g> }).collect_view()}
        }
        .into_any(),
        "garage" => view! {
            <rect width="1600" height="900" fill="#20252b"/>
            {(0..16).map(|i| view! { <rect x={i * 100} y="0" width="4" height="640" fill="#0b0d11"/> }).collect_view()}
            <rect x="0" y="640" width="1600" height="260" fill="#33373c"/>
            <path d="M120 640 v-90 l70 -20 l80 -90 h300 l100 90 l130 26 v84 z" fill="#8f2a20"/>
            <path d="M292 460 h110 v70 h-160 z M420 460 h130 l70 70 h-200 z" fill="#0f0e0d"/>
            <circle cx="270" cy="640" r="58" fill="#0f0e0d"/><circle cx="650" cy="640" r="58" fill="#0f0e0d"/>
            <circle cx="270" cy="640" r="26" fill="#b8b2a4"/><circle cx="650" cy="640" r="26" fill="#b8b2a4"/>
            {(0..9).map(|i| view! { <path d={format!("M800 560 L{} {}", 900 + i * 22, 470 + (i * 53) % 190)} stroke="#ffcf4a" stroke-width="5"/> }).collect_view()}
            <rect x="0" y="60" width="1600" height="26" fill="#e8b330" opacity="0.7"/>
        }
        .into_any(),
        "numbers" => view! {
            <rect width="1600" height="900" fill="#14231c"/>
            <rect x="80" y="90" width="960" height="380" fill="#0d1712" stroke="#e8b330" stroke-width="8"/>
            {(0..40).map(|i| view! { <text x={120 + (i % 8) * 115} y={160 + (i / 8) * 68} font-size="50" font-weight="900" fill={if i % 7 == 3 { "#e0261d" } else { "#f6f1e3" }} opacity="0.85" font-family="Georgia, serif">{format!("{:02}", (i * 37 + 11) % 100)}</text> }).collect_view()}
            <rect x="0" y="640" width="1600" height="260" fill="#4a2f1c"/>
            {(0..5).map(|i| view! { <g><rect x={120 + i * 200} y="590" width="120" height="56" rx="10" fill="#1a1714"/><rect x={106 + i * 200} y="560" width="148" height="30" rx="15" fill="#0f0e0d"/><circle cx={180 + i * 200} cy="616" r="18" fill="#f6f1e3"/></g> }).collect_view()}
        }
        .into_any(),
        "docks" => view! {
            <rect width="1600" height="900" fill="#101a2a"/>
            <circle cx="260" cy="170" r="70" fill="#f6f1e3" opacity="0.8"/>
            {(0..15).map(|i| view! { <g><rect x={40 + (i % 5) * 230} y={300 + (i / 5) * 125} width="220" height="118" fill={["#a33b2a", "#2e6b8a", "#d19a2e", "#4a7a4a", "#6a6f74"][(i * 3) % 5]}/><path d={(1..7).map(|k| format!("M{} {} v98", 40 + (i % 5) * 230 + k * 31, 310 + (i / 5) * 125)).collect::<String>()} stroke="#0f0e0d" stroke-width="5" opacity="0.4"/></g> }).collect_view()}
            <path d="M1180 700 V60 M900 70 H1580 M1180 60 L960 70 M700 70 H1180 M820 70 V290" stroke="#e06a2a" stroke-width="18" fill="none"/>
            <rect x="0" y="680" width="1600" height="220" fill="#16324a"/>
            {(0..12).map(|i| view! { <rect x={(i * 317) % 1500} y={720 + (i * 41) % 150} width="150" height="6" fill="#7fb2c8" opacity="0.5"/> }).collect_view()}
        }
        .into_any(),
        "gym" => view! {
            <rect width="1600" height="900" fill="#2b2622"/>
            {(0..3).map(|i| view! { <g><rect x={190 + i * 300} y="0" width="6" height="140" fill="#0f0e0d"/><rect x={145 + i * 300} y="140" width="96" height="260" rx="34" fill="#8f1d16"/><rect x={145 + i * 300} y="200" width="96" height="14" fill="#f6f1e3" opacity="0.7"/></g> }).collect_view()}
            <path d="M0 700 L260 520 H1240 L1600 700 V900 H0 z" fill="#d8d2c2"/>
            <path d="M0 640 L260 470 H1240 L1600 640 M0 560 L260 420 H1240 L1600 560" stroke="#e0261d" stroke-width="12" fill="none"/>
            <rect x="244" y="390" width="30" height="150" fill="#1a1714"/><rect x="1226" y="390" width="30" height="150" fill="#1a1714"/>
        }
        .into_any(),
        "pawn" => view! {
            <rect width="1600" height="900" fill="#1b2233"/>
            {(0..24).map(|i| view! { <g><rect x={70 + (i % 8) * 128} y={80 + (i / 8) * 165} width="112" height="145" fill="#0f1420"/>{match i % 4 {
                0 => view! { <circle cx={126 + (i % 8) * 128} cy={155 + (i / 8) * 165} r="34" stroke="#e8b330" stroke-width="11" fill="none"/> }.into_any(),
                1 => view! { <path d={format!("M{} {} v80 m-22 -10 a22 26 0 1 0 44 0 a22 26 0 1 0 -44 0", 126 + (i % 8) * 128, 100 + (i / 8) * 165)} stroke="#c9862e" stroke-width="10" fill="#7a4526"/> }.into_any(),
                2 => view! { <rect x={92 + (i % 8) * 128} y={120 + (i / 8) * 165} width="68" height="60" rx="8" fill="#b8b2a4"/> }.into_any(),
                _ => view! { <circle cx={126 + (i % 8) * 128} cy={155 + (i / 8) * 165} r="30" fill="#f6f1e3"/> }.into_any(),
            }}</g> }).collect_view()}
            <rect x="0" y="640" width="1600" height="260" fill="#4a3a22"/>
            {(0..20).map(|i| view! { <rect x={i * 82} y="0" width="8" height="640" fill="#0b0d11" opacity="0.75"/> }).collect_view()}
        }
        .into_any(),
        "club" => view! {
            <rect width="1600" height="900" fill="#170c22"/>
            {(0..6).map(|i| view! { <path transform="translate(-120 0)" d={format!("M{} 0 L{} 900 L{} 900 z", 250 + i * 230, i * 330, 180 + i * 330)} fill={["#ff3fa4", "#37e0ff", "#e8b330"][i % 3]} opacity="0.16"/> }).collect_view()}
            <circle cx="620" cy="150" r="82" fill="#d8d2e8"/>
            {(0..5).map(|i| view! { <path d={format!("M540 {} H700 M{} 70 V230", 85 + i * 32, 556 + i * 32)} stroke="#170c22" stroke-width="5"/> }).collect_view()}
            <rect x="0" y="640" width="1600" height="260" fill="#2a1540"/>
            {(0..28).map(|i| view! { <rect x={(i % 14) * 116} y={650 + (i / 14) * 116} width="108" height="108" fill={["#ff3fa4", "#37e0ff", "#4a2a6a", "#e8b330"][(i * 5 + i / 14) % 4]} opacity="0.4"/> }).collect_view()}
            {(0..9).map(|i| view! { <g fill="#0b0611"><circle cx={70 + i * 118} cy={540 + (i * 37) % 60} r="38"/><rect x={26 + i * 118} y={580 + (i * 37) % 60} width="88" height="330" rx="36"/></g> }).collect_view()}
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
    on_case: Callback<Reply>,
) -> impl IntoView {
    move || {
        let id = place.get()?;
        let city_id = city.get()?;
        let w = world.get()?;
        let c = w.city(&city_id)?.clone();
        let owner = w.gang(&city_id)?.clone();
        let l = lang.get();
        let (title, text, face) = match id.as_str() {
            "store" => (Key::PlaceStore, Key::StoreLine, "pops"),
            "precinct" => (Key::PlacePrecinct, Key::PrecinctLine, "brody"),
            _ => return None,
        };
        let text = t(l, text)
            .replace("{boss}", &owner.boss)
            .replace("{city}", &c.name)
            .replace("{power}", l.pick(&owner.name));
        let mine = me.with(|m| m.as_ref().is_some_and(|m| m.player.city == city_id));

        // The wall of the case, with the detective who runs it.
        let wall = (id == "precinct" && mine)
            .then(|| me.get())
            .flatten()
            .map(|m| view! { <CaseWall view=m year=w.date.year lang=l on_case/> });
        let on_wall = wall.is_some();

        let precinct = (id == "precinct").then(|| {
            let (heat, threat) = me.with(|m| {
                m.as_ref()
                    .filter(|m| m.player.city == city_id)
                    .map(|m| (m.player.heat, m.player.threat))
                    .unwrap_or((c.heat, None))
            });
            // The wall says it itself when the judge has signed.
            let warning = threat
                .filter(|t| !on_wall || t.kind != ThreatKind::Raid)
                .map(|th| {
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

        // What money buys here: a lawyer at the precinct, a doctor through Pops.
        let spend = match id.as_str() {
            "precinct" => Some((
                Spend::Lawyer,
                l.of("Hire a lawyer", "Prendre un avocat"),
                l.of("No raid, and two cards gone.", "Pas de descente, deux cartes en moins."),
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

        // Both places are where a player goes to be forgotten for a while.
        let act = Act::LayLow;
        let off = move || {
            me.with(|m| {
                m.as_ref().is_none_or(|m| {
                    m.first_night || m.situation.is_some() || m.player.hustle < act.cost()
                })
            })
        };
        let lay_low = (id == "store").then(|| {
            view! {
                <div class="scene-acts">
                    <button disabled=off on:click=move |_| on_act.run(act)>
                        <b>{i18n::act_name(l, act)}</b>
                        <small>{i18n::act_hint(l, act)}</small>
                        <span class="cost">{(0..act.cost()).map(|_| view! { <i></i> }).collect_view()}</span>
                    </button>
                </div>
            }
        });

        Some(view! {
            <div class="scene" class:on-wall=on_wall>
                {scenery(&id, "#c8201a")}
                <div class="scene-slash"></div>
                {cast::find(face).filter(|_| !on_wall).and_then(|m| m.src()).map(|src| view! { <img class="scene-face" src=src alt=""/> })}
                <section class="scene-card" aria-labelledby="scene-title" role="dialog" aria-modal="true">
                    <p class="scene-kicker">{c.name.clone()}</p>
                    <h2 id="scene-title">{t(l, title)}</h2>
                    {(!on_wall).then(|| view! { <p class="scene-line">{text}</p> })}
                    {precinct}
                    {wall}
                    {spend}
                    {(id == "precinct" && mine).then(|| crate::crew::bail_door(l, me, on_spend))}
                    {lay_low}
                    {(id == "store" && mine).then(|| me.with(|m| crate::runs::door(l, &w, m.as_ref()?, &city_id, place)))}
                    <button class="scene-out" on:click=move |_| place.set(None)>{t(l, Key::StepOutside)}</button>
                </section>
            </div>
        })
    }
}
