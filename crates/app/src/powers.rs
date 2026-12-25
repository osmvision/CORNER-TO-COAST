//! Levels on screen: the card that tells the player they moved up and offers two powers, the choice
//! that waits in the player's file, and the badges and street name they earned. The rules are in
//! the engine's powers.rs.

use engine::{Event, EventKind, StreetPower, Text, Theme, titles};
use leptos::prelude::*;

use crate::PlayerView;
use crate::i18n::Lang;

type Me = RwSignal<Option<PlayerView>>;

fn offer(v: &PlayerView) -> Option<(usize, Vec<&'static StreetPower>)> {
    v.player.power_offer(v.tick)
}

/// "Level 3": the first title is level 1.
pub fn level_no(l: Lang, level: usize) -> String {
    l.of("Level {n}", "Niveau {n}")
        .replace("{n}", &(level + 1).to_string())
}

/// The level and its title, for the player's file.
pub fn rank(l: Lang, v: &PlayerView) -> String {
    let title = v.player.says(&v.player.title().name);
    let colon = l.of(":", "\u{a0}:");
    format!(
        "{}{colon} {}",
        level_no(l, v.player.level()),
        l.pick(&title)
    )
}

fn theme_class(t: Theme) -> &'static str {
    match t {
        Theme::Muscle => "muscle",
        Theme::Mouth => "mouth",
        Theme::Money => "money",
    }
}

/// A power's words, in the player's language and gender.
fn worded(me: Me, l: Lang, x: &Text) -> String {
    me.with(|m| {
        m.as_ref().map_or_else(
            || l.pick(x).to_string(),
            |m| l.pick(&m.player.says(x)).to_string(),
        )
    })
}

/// The card of a choice that waits: for an older life, an heir, or a player who said "later".
pub fn waiting_card(v: &PlayerView) -> Option<Event> {
    let (level, _) = offer(v)?;
    let reward = if v.player.life.generation > 1 {
        Text {
            en: "The name is yours now. The tricks are not. Learn your own.".into(),
            fr: "Le nom est à toi maintenant. Les ficelles, non. Trouve les tiennes.".into(),
        }
    } else {
        Text {
            en: "You still have a choice to make here.".into(),
            fr: "Il te reste un choix à faire ici.".into(),
        }
    };
    Some(Event {
        // Never the number of a real event: those count up from one.
        seq: u64::MAX - level as u64,
        tick: v.tick,
        kind: EventKind::LevelUp {
            level: level as u8,
            title: v.player.says(&titles()[level].name),
            reward,
        },
    })
}

/// Which choice was already put in front of the player since the page opened.
pub type Asked = Option<(u32, usize)>;

/// A choice that came due since the last look, unless a level-up on its way already shows it.
/// Asked once; after that it waits in the player's file.
pub fn come_due(v: &PlayerView, fresh: &[Event], asked: &mut Asked) -> Option<Event> {
    let (level, _) = offer(v)?;
    let this = Some((v.player.life.generation, level));
    if *asked == this {
        return None;
    }
    *asked = this;
    let told = (fresh.iter()).any(|e| matches!(e.kind, EventKind::LevelUp { .. }));
    if told { None } else { waiting_card(v) }
}

/// A new level. When it comes with a choice, the card stays until the player picks or says "later";
/// when the pick earns a street name, the name gets the card to itself.
#[component]
pub fn LevelCard(
    level: u8,
    title: Text,
    reward: Text,
    me: Me,
    lang: RwSignal<Lang>,
    /// A power is on its way to the server.
    picking: RwSignal<bool>,
    on_power: Callback<String>,
    on_next: Callback<()>,
) -> impl IntoView {
    let two = Memo::new(move |_| me.with(|m| m.as_ref().and_then(offer).map(|(_, two)| two)));
    let called = move || me.with(|m| m.as_ref().and_then(|m| m.player.path.called.clone()));
    let was = StoredValue::new(untrack(called));
    let picked = RwSignal::new(None::<String>);
    let named = RwSignal::new(None::<Text>);
    // The answer is back: show the new name, or move on.
    Effect::new(move |_| {
        if picking.get() {
            return;
        }
        let Some(id) = picked.get_untracked() else {
            return;
        };
        picked.set(None);
        if !me.with_untracked(|m| m.as_ref().is_some_and(|m| m.player.has_power(&id))) {
            return;
        }
        match untrack(called) {
            Some(n) if was.get_value().as_ref() != Some(&n) => {
                was.set_value(Some(n.clone()));
                named.set(Some(n));
            }
            _ => on_next.run(()),
        }
    });
    let pick = move |id: String| {
        if !picking.get_untracked() {
            picked.set(Some(id.clone()));
            on_power.run(id);
        }
    };
    let choosing = move || named.with(Option::is_none) && two.with(Option::is_some);
    let level = usize::from(level);
    let (title, reward) = (StoredValue::new(title), StoredValue::new(reward));
    let say = move |x: StoredValue<Text>| move || x.with_value(|x| lang.get().pick(x).to_string());
    let go_on = move || {
        view! {
            <button type="button" class="primary" autofocus on:click=move |ev| { ev.stop_propagation(); on_next.run(()); }>
                {move || lang.get().of("Continue", "Continuer")}
            </button>
        }
    };
    let powers = move |two: Vec<&'static StreetPower>| {
        view! {
            <p class="power-ask">{move || lang.get().of("Pick one. It stays with you for life.", "Choisis-en un. Tu le gardes toute ta vie.")}</p>
            <div class="powers">
                {two.into_iter().map(|p| view! {
                    <button type="button" class=format!("power p-{}", theme_class(p.theme))
                        disabled=move || picking.get()
                        on:click=move |ev| { ev.stop_propagation(); pick(p.id.clone()); }>
                        <i>{move || lang.get().pick(&p.theme.name()).to_string()}</i>
                        <b>{move || worded(me, lang.get(), &p.name)}</b>
                        <span>{move || worded(me, lang.get(), &p.line)}</span>
                    </button>
                }).collect_view()}
            </div>
            <button type="button" class="power-later" disabled=move || picking.get()
                on:click=move |ev| { ev.stop_propagation(); on_next.run(()); }>
                {move || lang.get().of("Decide later", "Choisir plus tard")}
            </button>
        }
    };
    view! {
        <div class="celebrate big level" class:choosing=choosing
            on:click=move |_| if !untrack(choosing) { on_next.run(()) }>
            <div class="cel-burst"></div>
            <img class="cel-face" src="/cast/pops.webp" alt=""/>
            {move || match named.get() {
                Some(name) => view! {
                    <section class="cel-card name-card" role="dialog" aria-modal="true" aria-labelledby="cel-title">
                        <span class="cel-kicker">{move || lang.get().of("Your street name", "Ton nom de rue")}</span>
                        <h2 class="cel-title" id="cel-title">{move || upper_first(lang.get().pick(&name))}</h2>
                        <p>{move || lang.get().of("That's what people call you now.", "C'est comme ça qu'on t'appelle, maintenant.")}</p>
                        {go_on()}
                    </section>
                }.into_any(),
                None => view! {
                    <section class="cel-card" role="dialog" aria-modal="true" aria-labelledby="cel-title">
                        <span class="cel-kicker">{move || level_no(lang.get(), level)}</span>
                        <h2 class="cel-title" id="cel-title">{say(title)}</h2>
                        <p>{say(reward)}</p>
                        {move || match two.get() {
                            Some(two) => powers(two).into_any(),
                            None => go_on().into_any(),
                        }}
                    </section>
                }.into_any(),
            }}
        </div>
    }
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// In the player's file: the street name, the powers picked, and the choice that waits.
#[component]
pub fn StreetFile(me: Me, lang: RwSignal<Lang>, on_open: Callback<()>) -> impl IntoView {
    let path = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref().map(|m| {
                let p = &m.player.path;
                (p.called.clone(), p.picks.clone(), offer(m).is_some())
            })
        })
    });
    move || {
        let (called, picks, waits) = path.get()?;
        if picks.is_empty() && !waits {
            return None;
        }
        let l = lang.get();
        let badges = (picks.iter())
            .filter_map(|id| engine::street_power(id))
            .map(|p| {
                view! {
                    <li class=format!("p-{}", theme_class(p.theme))>
                        <b>{worded(me, l, &p.name)}</b>
                        <span>{worded(me, l, &p.line)}</span>
                    </li>
                }
            })
            .collect_view();
        Some(view! {
            <div class="street-file">
                {called.map(|n| view! {
                    <p class="street-called">{l.of("They call you", "On t'appelle")}" "<b>{l.pick(&n).to_string()}</b></p>
                })}
                {waits.then(|| view! {
                    <button type="button" class="power-wait" on:click=move |_| on_open.run(())>
                        {l.of("A power is waiting: choose", "Un pouvoir t'attend : choisis")}
                    </button>
                })}
                {(!picks.is_empty()).then(|| view! { <ul class="badges">{badges}</ul> })}
            </div>
        })
    }
}

/// The tag on a choice only this kind of player gets, and why.
pub fn only_tag(l: Lang, why: &Text) -> AnyView {
    view! {
        <span class="only">
            <i>{l.of("Only you", "Rien que toi")}</i>
            " "{l.of("because ", "car ")}{l.pick(why).to_string()}
        </span>
    }
    .into_any()
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    const ID: &str = "card-test-0001";

    /// An older life, several levels up and without a single power.
    fn old_life() -> engine::World {
        let mut w = engine::starting_world(3).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Rosa Vance", "", &city).unwrap();
        w.players[0].situation = None;
        w.players[0].rep = titles()[5].rep;
        w
    }

    #[test]
    fn a_waiting_choice_is_asked_once_and_never_beside_a_level_up() {
        let mut w = old_life();
        let v = crate::view_for(&w, ID).unwrap();
        let mut asked = None;
        let card = come_due(&v, &[], &mut asked).expect("the first level waits");
        assert!(matches!(card.kind, EventKind::LevelUp { level: 1, .. }));
        assert_eq!(come_due(&v, &[], &mut asked), None, "asked once");
        assert!(waiting_card(&v).is_some(), "it still waits in the file");

        let mut fresh_page = None;
        assert_eq!(come_due(&v, &[card], &mut fresh_page), None);

        w.pick_power(ID, "stare").unwrap();
        let v = crate::view_for(&w, ID).unwrap();
        assert_eq!(come_due(&v, &[], &mut asked), None, "time to breathe");
        w.tick += 60 * engine::TICKS_PER_WEEK;
        let v = crate::view_for(&w, ID).unwrap();
        let next = come_due(&v, &[], &mut asked).expect("then the second one");
        assert!(matches!(next.kind, EventKind::LevelUp { level: 2, .. }));
    }
}
