//! The neighbourhood: three drawn streets, nine places. Tap one and you walk up to it, then pick up
//! what to use there: binoculars, a fist, a roll of bills, or your mouth.
//!
//! Phone first: the nine places fit without scrolling, and so does the place you stand in front of.
//! The drawings are the `hood/*.svg` files; `.lit` in them takes the colour of whoever holds the place.

use engine::{
    Approach, Blocker, Corner, Holder, Player, Spend, TAKE_COST, Upgrade, YOU, corner, corners,
    districts,
};
use leptos::prelude::*;

use crate::i18n::{Lang, money};
use crate::map3d::rivals;
use crate::{PlayerView, WorldView};

fn drawing(corner: &str) -> &'static str {
    match corner {
        "stoop" => include_str!("hood/stoop.svg"),
        "kim" => include_str!("hood/kim.svg"),
        "shelter" => include_str!("hood/shelter.svg"),
        "goldstar" => include_str!("hood/goldstar.svg"),
        "rialto" => include_str!("hood/rialto.svg"),
        "cabstand" => include_str!("hood/cabstand.svg"),
        "dock9" => include_str!("hood/dock9.svg"),
        "barber" => include_str!("hood/barber.svg"),
        _ => include_str!("hood/overpass.svg"),
    }
}

/// The picture of whoever stands in front of a place: you at yours, and the one who keeps it at the
/// others. The only place that decides it.
fn keeper(p: &Player, corner: &str) -> String {
    let face = match corner {
        _ if p.holder(corner) == Holder::You => &p.identity.portrait,
        _ => guard(corner),
    };
    format!("/cast/{face}.webp")
}

/// Who stands on a corner that is not yours: people of the street, never someone from the story.
/// The same person is in the street, on the place's card and in the game you play there.
pub fn guard(corner: &str) -> &'static str {
    match corner {
        "kim" => "kim",
        "stoop" => "g-7",
        "shelter" => "g-2",
        "cabstand" => "g-3",
        "dock9" => "g-4",
        "goldstar" => "g-8",
        "rialto" => "g-6",
        "overpass" => "g-1",
        "barber" => "g-5",
        _ => "soldier",
    }
}

/// A corner's name standing alone: "the Rialto marquee" starts with a capital there.
pub fn title(l: Lang, c: &Corner) -> String {
    let name = l.pick(&c.name);
    let mut rest = name.chars();
    rest.next()
        .map(|first| first.to_uppercase().chain(rest).collect())
        .unwrap_or_default()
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

/// Whoever holds a corner, as the player's city sees it.
#[derive(Clone, PartialEq)]
struct Who {
    class: &'static str,
    ink: String,
    name: String,
    /// The emblem on their flag; nobody has none.
    logo: Option<String>,
}

fn who(l: Lang, w: &WorldView, p: &Player, h: Holder) -> Who {
    let owner = w.gang(&p.city);
    let rival = rivals(w, &p.city).first().copied();
    match h {
        Holder::You => Who {
            class: "you",
            ink: "var(--red)".into(),
            name: l.of("You", "Toi").into(),
            logo: Some(YOU.into()),
        },
        Holder::Open => Who {
            class: "open",
            ink: "#a9b4c6".into(),
            name: l.of("Nobody yet", "Personne").into(),
            logo: None,
        },
        Holder::Owner => Who {
            class: "owner",
            ink: owner.map_or("#888".into(), |p| p.ink.clone()),
            name: owner.map_or_else(String::new, |p| l.pick(&p.name).to_string()),
            logo: owner.map(|p| p.id.clone()),
        },
        Holder::Rival => Who {
            class: "rival",
            ink: rival.map_or("#777".into(), |p| p.ink.clone()),
            name: rival.map_or_else(
                || l.of("A rival crew", "Une bande rivale").to_string(),
                |p| l.pick(&p.name).to_string(),
            ),
            logo: rival.map(|p| p.id.clone()),
        },
    }
}

/// A place as the street shows it.
#[derive(Clone, PartialEq)]
struct Look {
    who: Who,
    take: i64,
    contested: bool,
    goal: bool,
}

fn look(l: Lang, w: &WorldView, p: &Player, id: &str) -> Look {
    Look {
        who: who(l, w, p, p.holder(id)),
        take: p.take_of(id),
        contested: p.contested.as_deref() == Some(id),
        goal: p.goal_corner().is_some_and(|c| c.id == id),
    }
}

/// Something to pick up in front of a place.
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Take(Approach),
    Buy(Spend),
}

const TOOLS: [Tool; 4] = [
    Tool::Buy(Spend::Scout),
    Tool::Take(Approach::Force),
    Tool::Take(Approach::Pay),
    Tool::Take(Approach::Talk),
];

impl Tool {
    fn drawing(self) -> &'static str {
        match self {
            Tool::Take(Approach::Force) => include_str!("hood/force.svg"),
            Tool::Take(Approach::Pay) => include_str!("hood/pay.svg"),
            Tool::Take(Approach::Talk) => include_str!("hood/talk.svg"),
            Tool::Buy(Spend::Front) => include_str!("hood/front.svg"),
            Tool::Buy(Spend::Safehouse) => include_str!("hood/safehouse.svg"),
            Tool::Buy(_) => include_str!("hood/watch.svg"),
        }
    }

    fn word(self, l: Lang) -> &'static str {
        match self {
            Tool::Take(Approach::Force) => l.of("Force", "Force"),
            Tool::Take(Approach::Pay) => l.of("Pay", "Payer"),
            Tool::Take(Approach::Talk) => l.of("Talk", "Parler"),
            Tool::Buy(Spend::Front) => l.of("Front", "Façade"),
            Tool::Buy(Spend::Safehouse) => l.of("Safehouse", "Cache"),
            Tool::Buy(_) => l.of("Watch", "Guetter"),
        }
    }

    /// The one line under what you buy for your own corner, and part of every spoken name.
    fn hint(self, l: Lang) -> &'static str {
        match self {
            Tool::Take(Approach::Force) => l.of(
                "Your crew walks in. Someone can get hurt",
                "Ton équipe débarque. Il peut y avoir un blessé",
            ),
            Tool::Take(Approach::Pay) => l.of(
                "Buy the corner. If they say no, half the money is gone",
                "Acheter le coin. S'ils refusent, la moitié de l'argent est perdue",
            ),
            Tool::Take(Approach::Talk) => l.of(
                "Respect and a good word. It rarely works on a gang",
                "Du respect et une bonne parole. Ça marche rarement avec un gang",
            ),
            Tool::Buy(Spend::Front) => l.of(
                "A real shop: half as much again, every week",
                "Une vraie boutique\u{a0}: moitié plus, chaque semaine",
            ),
            Tool::Buy(Spend::Safehouse) => l.of(
                "Hides cash: a raid takes less, and no corner",
                "Cache l'argent\u{a0}: une descente prend moins, et aucun coin",
            ),
            Tool::Buy(_) => l.of(
                "Ask around first: better chances on your next try here",
                "Se renseigner d'abord\u{a0}: de meilleures chances à ta prochaine tentative ici",
            ),
        }
    }
}

/// How a tool stands right now.
#[derive(Clone, PartialEq)]
struct State {
    chance: Option<u8>,
    price: Option<i64>,
    heat: i16,
    /// Already bought or done.
    done: bool,
    /// Why it cannot be used.
    why: Option<String>,
}

fn state(l: Lang, v: &PlayerView, id: &str, tool: Tool) -> State {
    let p = &v.player;
    let mut s = match tool {
        Tool::Take(a) => {
            let odds = p.odds(id, a);
            State {
                chance: Some(odds.chance),
                price: (odds.cash > 0).then_some(odds.cash),
                heat: odds.heat,
                done: false,
                why: odds.blocker.map(|b| blocker_text(l, b)),
            }
        }
        Tool::Buy(what) => {
            let price = p.spend_cost(what, id);
            State {
                chance: None,
                price,
                heat: 0,
                done: price.is_none(),
                why: match price {
                    None if what == Spend::Scout => Some(
                        l.of(
                            "You asked around: your chances here are already better.",
                            "C'est fait\u{a0}: tes chances ici sont déjà meilleures.",
                        )
                        .to_owned(),
                    ),
                    Some(cost) if p.cash < cost => Some(blocker_text(l, Blocker::NoCash)),
                    _ => None,
                },
            }
        }
    };
    if v.situation.is_some() && s.why.is_none() {
        s.why = Some(
            l.of(
                "Answer the scene on screen first.",
                "Réponds d'abord à la scène en cours.",
            )
            .to_owned(),
        );
    }
    s
}

/// Everything about a tool in words, for those who do not see it.
fn spoken(l: Lang, tool: Tool, s: &State) -> String {
    let mut all = vec![tool.word(l).to_owned(), tool.hint(l).to_owned()];
    if let Some(n) = s.chance {
        all.push(
            l.of("{n}% chance", "{n}\u{a0}% de chances")
                .replace("{n}", &n.to_string()),
        );
    }
    match s.price {
        Some(cost) => all.push(money(l, cost)),
        None if !s.done => all.push(l.of("no cash", "sans argent").to_owned()),
        None => {}
    }
    if let Tool::Take(_) = tool {
        all.push(format!("{} +{}", l.of("heat", "pression"), s.heat));
        all.push(format!("{} {TAKE_COST}", l.of("energy", "énergie")));
    }
    let mut text = all.join(", ");
    if let Some(why) = &s.why {
        text.push_str(". ");
        text.push_str(why);
    }
    text
}

fn per_week(l: Lang, take: i64) -> String {
    l.of("{n} a week", "{n} par semaine")
        .replace("{n}", &money(l, take))
}

/// Their flag planted in front of the place, or a "free" tag on the same pole.
fn flag(l: Lang, who: &Who) -> impl IntoView + use<> {
    let cloth = match &who.logo {
        Some(id) => {
            view! { <img src=format!("/logos/{id}.svg") alt="" width="26" height="26"/> }.into_any()
        }
        None => l.of("Free", "Libre").into_any(),
    };
    view! { <span class=format!("hood-flag {}", who.class) aria-hidden="true"><b>{cloth}</b></span> }
}

/// `open` is `None` when the sheet is closed, `Some("")` for the streets, `Some(id)` in front of a place.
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
    // Where the player stood before this view: the camera leaves from there, and so does the focus.
    let from = StoredValue::new(None::<String>);
    let at = Memo::new(move |_| {
        let id = open.get()?;
        (me.with(Option::is_some) && world.with(Option::is_some))
            .then(|| corner(&id).map_or_else(String::new, |c| c.id.clone()))
    });
    let close = move |_| open.set(None);

    move || {
        let Some(id) = at.get() else {
            from.set_value(None);
            return None;
        };
        let l = lang.get();
        let before = from.get_value();
        from.set_value(Some(id.clone()));
        let arrival = match &before {
            None => "arrive",
            Some(was) if *was == id => "",
            Some(_) => "walk",
        };
        if arrival == "walk" {
            follow();
        }
        let inside = corner(&id);
        let class = format!(
            "hood {} {arrival}",
            if inside.is_some() {
                "hood-place"
            } else {
                "hood-street"
            }
        );
        let label = match inside {
            Some(c) => title(l, c),
            None => l.of("The neighbourhood", "Le quartier").to_owned(),
        };
        let spot = inside.map_or_else(|| before.unwrap_or_default(), |c| c.id.clone());
        let body = match inside {
            Some(c) => view! { <Place c me world lang=l fill on_take on_spend/> }.into_any(),
            None => view! { <Streets open me world lang=l last=spot.clone()/> }.into_any(),
        };
        let back = inside.map(|_| {
            view! {
                <button type="button" class="hood-back" on:click=move |_| open.set(Some(String::new()))
                    aria-label=l.of("Back to the street", "Retour à la rue")>
                    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 4L7 12L15 20"/></svg>
                </button>
            }
        });
        let held = inside.is_none().then(|| {
            view! {
                <p>{move || {
                    let held = me.with(|m| m.as_ref().map_or(0, |m| m.player.owned()));
                    l.of("{n} of {all} are yours", "{n} sur {all} à toi")
                        .replace("{n}", &held.to_string())
                        .replace("{all}", &corners().len().to_string())
                }}</p>
            }
        });
        let heading = label.clone();
        Some(view! {
            <div class="sheet-scrim hood-scrim" on:click=close></div>
            <aside class=class style=camera(&spot) role="dialog" aria-modal="true" aria-label=label>
                <header>
                    {back}
                    <div><h2 tabindex="-1">{heading}</h2>{held}</div>
                    <button type="button" class="hood-close" on:click=close aria-label=l.of("Close", "Fermer")>"×"</button>
                </header>
                {body}
            </aside>
        })
    }
}

/// Moves the focus along with the player: to the place just left, or to the name of the one reached.
/// The sheet itself stays, so `dialogs.js` sees nothing change.
fn follow() {
    #[cfg(feature = "hydrate")]
    request_animation_frame(|| {
        use wasm_bindgen::JsCast;
        let find = |s: &str| document().query_selector(s).ok().flatten();
        let target = find(".hood [data-focus]").or_else(|| find(".hood h2"));
        if let Some(e) = target.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = e.focus();
        }
    });
}

/// Where a place is on the street, so that walking up to it starts from there.
fn camera(id: &str) -> String {
    let Some(c) = corner(id) else {
        return String::new();
    };
    let row = districts().iter().position(|d| d.id == c.district);
    let col = corners()
        .iter()
        .filter(|o| o.district == c.district)
        .position(|o| o.id == c.id);
    let third = |n: Option<usize>| 17 + 33 * n.unwrap_or(1);
    format!("--x: {}%; --y: {}%", third(col), third(row))
}

/// The three streets, one above the other, three places on each.
#[component]
fn Streets(
    open: RwSignal<Option<String>>,
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: Lang,
    /// The place just left: the focus goes back to it.
    last: String,
) -> impl IntoView {
    let l = lang;
    let spot = move |c: &'static Corner, last: bool| {
        let name = title(l, c);
        let now = Memo::new(move |_| {
            me.with(|m| world.with(|w| Some(look(l, w.as_ref()?, &m.as_ref()?.player, &c.id))))
        });
        let label = {
            let name = name.clone();
            move || {
                let k = now.get()?;
                let mut text = format!("{name}. {}. {}", k.who.name, per_week(l, k.take));
                if k.contested {
                    text.push_str(l.of(". They want it back", ". Ils veulent le récupérer"));
                }
                if k.goal {
                    text.push_str(l.of(". Your next step", ". Ta prochaine étape"));
                }
                Some(text)
            }
        };
        view! {
            <button type="button" class="hood-spot" data-focus=last.then_some("") aria-label=label
                class:contested=move || now.with(|k| k.as_ref().is_some_and(|k| k.contested))
                style=move || now.with(|k| k.as_ref().map(|k| format!("--holder: {}", k.who.ink)))
                on:click=move |_| open.set(Some(c.id.clone()))>
                <span class="hood-art">
                    <span class="hood-drawing" inner_html=drawing(&c.id)></span>
                    {move || now.get().map(|k| view! {
                        {flag(l, &k.who)}
                        {if k.contested {
                            Some(view! { <i class="hood-mark alarm">"!"</i> })
                        } else {
                            k.goal.then(|| view! { <i class="hood-mark goal">"▼"</i> })
                        }}
                        <em class="hood-price">{money(l, k.take)}</em>
                    })}
                </span>
                <b class="hood-name">{name}</b>
            </button>
        }
    };
    let rows = districts()
        .iter()
        .map(|d| {
            let spots = corners()
                .iter()
                .filter(|c| c.district == d.id)
                .map(|c| spot(c, c.id == last))
                .collect_view();
            view! {
                <section class=format!("hood-row {}", d.id)>
                    <h3>{l.pick(&d.name).to_string()}</h3>
                    <div class="hood-spots">{spots}</div>
                </section>
            }
        })
        .collect_view();
    view! { <div class="hood-streets">{rows}</div> }
}

/// In front of one place: who stands there, and what to pick up.
#[component]
fn Place(
    c: &'static Corner,
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: Lang,
    fill: Callback<String, String>,
    on_take: Callback<(String, Approach)>,
    on_spend: Callback<(Spend, String)>,
) -> impl IntoView {
    let l = lang;
    // The tool whose reason is being read.
    let asked = RwSignal::new(None::<Tool>);
    let now = Memo::new(move |_| {
        me.with(|m| world.with(|w| Some(look(l, w.as_ref()?, &m.as_ref()?.player, &c.id))))
    });
    let mine = Memo::new(move |_| now.with(|k| k.as_ref().is_some_and(|k| k.who.class == "you")));
    let state_of = move |tool: Tool| {
        Memo::new(move |_| me.with(|m| m.as_ref().map(|m| state(l, m, &c.id, tool))))
    };

    let face = Memo::new(move |_| me.with(|m| m.as_ref().map(|m| keeper(&m.player, &c.id))));

    let button = move |tool: Tool| {
        let s = state_of(tool);
        let blocked = move || s.with(|s| s.as_ref().is_none_or(|s| s.why.is_some() || s.done));
        let press = move |_| {
            if blocked() {
                asked.set(Some(tool));
                return;
            }
            asked.set(None);
            match tool {
                Tool::Take(a) => on_take.run((c.id.clone(), a)),
                Tool::Buy(what) => on_spend.run((what, c.id.clone())),
            }
        };
        let own = matches!(tool, Tool::Buy(Spend::Front | Spend::Safehouse));
        view! {
            <button type="button" class="hood-tool"
                class:done=move || s.with(|s| s.as_ref().is_some_and(|s| s.done))
                aria-disabled=move || blocked().then_some("true")
                aria-label=move || s.with(|s| s.as_ref().map(|s| spoken(l, tool, s)))
                on:focus=move |_| asked.set(blocked().then_some(tool))
                on:click=press>
                <span class="hood-thing" inner_html=tool.drawing()></span>
                <b>{tool.word(l)}</b>
                <span class="hood-odds">
                    {move || s.get().map(|s| view! {
                        {s.chance.map(|n| view! { <em>{l.of("{n}%", "{n}\u{a0}%").replace("{n}", &n.to_string())}</em> })}
                        {s.price.map(|n| view! { <span class="hood-cost">{money(l, n)}</span> })}
                        {s.done.then(|| view! { <span class="hood-done">"✓"</span> })}
                    })}
                </span>
                {own.then(|| view! { <small>{tool.hint(l)}</small> })}
            </button>
        }
    };

    // What is said over the tools: the reason just asked for, the one that blocks them all, or the
    // energy a try costs.
    let takes = Approach::ALL.map(|a| state_of(Tool::Take(a)));
    let asked_why = move || {
        let tool = asked.get()?;
        me.with(|m| state(l, m.as_ref()?, &c.id, tool).why)
    };
    let shared_why = move || {
        let mut all = takes.iter().map(|s| s.with(|s| s.as_ref()?.why.clone()));
        let first = all.next()??;
        all.all(|w| w.as_ref() == Some(&first)).then_some(first)
    };
    let note = move || {
        if let Some(why) = asked_why() {
            return Some(view! { <p class="hood-note why">{why}</p> }.into_any());
        }
        if mine.get() {
            let warn = now.with(|k| k.as_ref().is_some_and(|k| k.contested));
            return warn.then(|| {
                let text = l.of(
                    "They want it back. Expect a visit.",
                    "Ils veulent le récupérer. Attends-toi à une visite.",
                );
                view! { <p class="hood-note why">{text}</p> }.into_any()
            });
        }
        if let Some(why) = shared_why() {
            return Some(view! { <p class="hood-note why">{why}</p> }.into_any());
        }
        let left = me.with(|m| m.as_ref().map_or(0, |m| m.player.hustle));
        let text = l
            .of(
                "{n} energy a try. You have {left}.",
                "{n} d'énergie par essai. Il t'en reste {left}.",
            )
            .replace("{n}", &TAKE_COST.to_string())
            .replace("{left}", &left.to_string());
        Some(view! { <p class="hood-note"><i aria-hidden="true">"⚡"</i>{text}</p> }.into_any())
    };

    let tools = move || {
        if !mine.get() {
            return view! { <div class="hood-tools">{TOOLS.map(button).collect_view()}</div> }
                .into_any();
        }
        // One of the two fits on a corner: once it is there, it is the only one shown.
        let built =
            Memo::new(move |_| me.with(|m| m.as_ref()?.player.spot(&c.id).and_then(|s| s.upgrade)));
        view! {
            <div class="hood-tools own">
                {move || {
                    let front = button(Tool::Buy(Spend::Front));
                    let safe = button(Tool::Buy(Spend::Safehouse));
                    match built.get() {
                        Some(Upgrade::Front) => front.into_any(),
                        Some(Upgrade::Safehouse) => safe.into_any(),
                        None => (front, safe).into_any(),
                    }
                }}
            </div>
        }
        .into_any()
    };

    view! {
        <div class="hood-scene" style=move || now.with(|k| k.as_ref().map(|k| format!("--holder: {}", k.who.ink)))>
            <div class="hood-view">
                <span class="hood-drawing" inner_html=drawing(&c.id)></span>
                {move || face.get().map(|src| view! { <img class="hood-who" src=src alt=""/> })}
            </div>
            {move || now.get().map(|k| view! {
                <p class="hood-holder">{flag(l, &k.who)}<b>{k.who.name.clone()}</b></p>
                <p class="hood-price">{per_week(l, k.take)}</p>
            })}
        </div>
        <div class="hood-low">
            <p class="hood-line">{move || fill.run(l.pick(&c.line).to_string())}</p>
            <div class="hood-say" aria-live="polite">{note}</div>
            {tools}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_corner_has_its_own_drawing() {
        let drawn: std::collections::HashSet<_> =
            corners().iter().map(|c| drawing(&c.id)).collect();
        assert_eq!(drawn.len(), corners().len());
    }
}
