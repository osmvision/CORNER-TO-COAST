//! The rival on the page: a wanted poster in the player's file, and a full face when they act.

use engine::{Feud, FoeMove, RivalBeat, Text, Tone};
use leptos::prelude::*;

use crate::PlayerView;
use crate::cast;
use crate::i18n::{self, Lang};

/// Brings the poster into view once the file is open.
pub fn show_poster() {
    #[cfg(feature = "hydrate")]
    set_timeout(
        || {
            if let Some(e) = document().get_element_by_id("rival") {
                e.scroll_into_view();
            }
        },
        std::time::Duration::from_millis(60),
    );
}

fn quote(text: &str) -> String {
    text.trim_matches(['"', '«', '»', ' ', '\u{a0}'])
        .to_string()
}

#[component]
pub fn WantedPoster(
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    busy: RwSignal<bool>,
    sheet: RwSignal<Option<String>>,
    on_move: Callback<FoeMove>,
) -> impl IntoView {
    let state = Memo::new(move |_| {
        me.with(|m| {
            let m = m.as_ref()?;
            let n = m.player.nemesis.clone().filter(|n| {
                n.feud != Feud::Ahead && n.feud != Feud::Faded && (n.step > 0 || n.line.is_some())
            })?;
            // The corners they took from the player, else the easiest one of theirs.
            let odds = |id: &str| m.player.odds(id, engine::Approach::Force).chance;
            let theirs = engine::corners()
                .iter()
                .filter(|c| m.player.holder(&c.id) == engine::Holder::Rival)
                .max_by_key(|c| odds(&c.id));
            let mine = m.player.foe_holds();
            let back = !mine.is_empty();
            let held: Vec<(String, Text, bool)> = if back {
                mine
            } else {
                theirs.into_iter().collect()
            }
            .into_iter()
            .take(2)
            .map(|c| (c.id.clone(), c.name.clone(), back))
            .collect();
            let options = m
                .player
                .foe_options(m.tick)
                .iter()
                .map(|o| (o.what, o.cash, o.energy, o.chance, o.wait))
                .collect::<Vec<_>>();
            let blocked = m.first_night
                || m.situation.is_some()
                || m.player.in_prison()
                || m.player.life.health < engine::HURT_HEALTH;
            let purse = (m.player.cash, m.player.hustle, m.player.foe_loot());
            Some((n, held, options, purse, blocked, m.player.foe_corners()))
        })
    });
    move || {
        let (n, held, options, (cash, hustle, loot), blocked, corners) = state.get()?;
        let l = lang.get();
        let member = cast::find(&n.cast_id())?;
        let gang = fill.run(member.role(l).to_string());
        let line = n.line.as_ref().map(|t| fill.run(l.pick(t).to_string()));
        let coming = n.coming.as_ref().and_then(|c| engine::corner(&c.corner));
        let stamp = match n.feud {
            Feud::Won => Some(l.of("Beaten", "Fini")),
            Feud::Lost => Some(l.of("They won", "Gagnant")),
            Feud::Settled => Some(l.of("At peace", "En paix")),
            _ => None,
        };
        let strength = n.strength;
        Some(view! {
            <section class="panel wanted" id="rival" class:over=stamp.is_some()>
                <header>
                    <h3>{l.of("The one who's after you", "Qui en a après toi")}</h3>
                </header>
                <div class="wanted-top">
                    <figure class="wanted-face">
                        {member.src().map(|src| view! { <img src=src alt=""/> })}
                        {stamp.map(|s| view! { <figcaption>{s}</figcaption> })}
                    </figure>
                    <div class="wanted-who">
                        <b>{member.name(l)}</b>
                        <small>{gang}</small>
                        {line.map(|t| view! { <p class="wanted-line">{t}</p> })}
                    </div>
                </div>
                {stamp.is_none().then(|| view! {
                    <div class="wanted-strength">
                        <span>{l.of("Strength", "Force")}</span>
                        <span class="wanted-bar" role="img" aria-label=format!("{strength}/100")>
                            <i style=format!("width: {strength}%")></i>
                        </span>
                        <b>{strength}</b>
                    </div>
                    <p class="wanted-holds">{match corners {
                        0 => l.of("Holds no corner here.", "Ne tient aucun coin ici.").to_string(),
                        1 => l.of("Holds 1 corner here.", "Tient 1 coin ici.").to_string(),
                        n => l.of("Holds {n} corners here.", "Tient {n} coins ici.").replace("{n}", &n.to_string()),
                    }}</p>
                })}
                {coming.map(|c| view! {
                    <p class="wanted-coming"><b>"!"</b>{l.of("Coming for it within the week: {c}.", "{c} : visite prévue dans la semaine.")
                        .replace("{c}", l.pick(&c.name))}</p>
                })}
                {(!held.is_empty() && n.feud == Feud::On).then(|| view! {
                    <div class="wanted-moves">
                        {held.into_iter().map(|(id, name, back)| view! {
                            <button type="button" class="retake" on:click=move |_| sheet.set(Some(id.clone()))>
                                <b>{if back { l.of("Take it back", "Le reprendre") } else { l.of("Take one of theirs", "Leur prendre un coin") }}</b>
                                <small>{l.pick(&name).to_string()}</small>
                            </button>
                        }).collect_view()}
                    </div>
                })}
                {(!options.is_empty()).then(|| view! {
                    <div class="wanted-moves own">
                        {options.into_iter().map(|(what, cost, energy, chance, wait)| {
                            let (name, what_for) = match what {
                                FoeMove::HitMoney => (
                                    l.of("Hit their money", "Frapper leur argent"),
                                    l.of("{p}% chance of {m}, heat up", "{p} % de chances, {m}, pression en hausse")
                                        .replace("{p}", &chance.to_string())
                                        .replace("{m}", &i18n::money(l, loot)),
                                ),
                                FoeMove::TurnMan => (
                                    l.of("Turn one of theirs", "Retourner un des leurs"),
                                    l.of("{m}, and you hear their plans", "{m}, et tu connais leurs plans")
                                        .replace("{m}", &i18n::money(l, cost)),
                                ),
                            };
                            let hint = if wait > 0 {
                                l.of("Again in {n} weeks.", "Possible dans {n} semaines.").replace("{n}", &wait.to_string())
                            } else if cash < cost {
                                l.of("Needs {m}.", "Il faut {m}.").replace("{m}", &i18n::money(l, cost))
                            } else if hustle < energy {
                                l.of("Needs {n} energy.", "Il faut {n} d'énergie.").replace("{n}", &energy.to_string())
                            } else {
                                what_for
                            };
                            let off = blocked || wait > 0 || cash < cost || hustle < energy;
                            view! {
                                <button type="button" disabled=move || off || busy.get() on:click=move |_| on_move.run(what)>
                                    <b>{name}</b>
                                    <small>{hint}</small>
                                    <span class="cost" aria-hidden="true">{(0..energy).map(|_| view! { <i></i> }).collect_view()}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                })}
            </section>
        })
    }
}

/// The rival, full face, saying it to yours.
#[component]
pub fn RivalSays(
    beat: RivalBeat,
    who: String,
    name: String,
    text: Text,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    #[prop(into)] on_next: Callback<()>,
) -> impl IntoView {
    let src = cast::find(&who).and_then(|m| m.src());
    let (kicker, tone) = match beat {
        RivalBeat::Taunt => (("Your rival", "Ton rival"), Tone::Bad),
        RivalBeat::Warning => (
            ("One week's warning", "Une semaine pour te préparer"),
            Tone::Bad,
        ),
        RivalBeat::Held => (("You held", "Tu as tenu bon"), Tone::Good),
        RivalBeat::Took => (("Corner lost", "Coin perdu"), Tone::Bad),
        RivalBeat::Hit => (("Good hit", "Joli coup"), Tone::Good),
        RivalBeat::Won => (
            ("It's over: you won", "C'est fini : tu as gagné"),
            Tone::Good,
        ),
        RivalBeat::Beaten => (("You lost this one", "Tu as perdu cette fois"), Tone::Bad),
        RivalBeat::Settled => (("Peace", "La paix"), Tone::Plain),
        RivalBeat::Echo => (("Years later", "Des années après"), Tone::Plain),
    };
    let class = match tone {
        Tone::Good => "good",
        Tone::Bad => "bad",
        Tone::Plain => "plain",
    };
    // Only their own words go in the bubble's quotes; a line that tells what happened stays plain.
    let spoken = text.en.starts_with('"') && text.en.ends_with('"');
    view! {
        <div class=format!("celebrate rival {class}") on:click=move |_| on_next.run(())>
            <div class="rival-burst"></div>
            {src.map(|src| view! { <img class="rival-face" src=src alt=""/> })}
            <section class="rival-card" role="dialog" aria-modal="true" aria-labelledby="rival-name">
                <span class="rival-kicker">{move || lang.get().of(kicker.0, kicker.1)}</span>
                <h2 id="rival-name">{name}</h2>
                <p class:spoken=spoken>{move || {
                    let t = fill.run(lang.get().pick(&text).to_string());
                    if spoken { quote(&t) } else { t }
                }}</p>
                <button class="primary" autofocus>{move || crate::i18n::t(lang.get(), crate::i18n::Key::Continue)}</button>
            </section>
        </div>
    }
}
