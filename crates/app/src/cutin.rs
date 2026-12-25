use std::time::Duration;

use engine::{Situation, Tone};
use leptos::prelude::*;

use crate::Door;
use crate::cast;
use crate::i18n::{Key, Lang, t};

#[derive(Clone)]
pub struct StageChoice {
    pub label: Signal<String>,
    pub hint: Signal<String>,
    pub faces: Vec<String>,
    /// Shown greyed out with the reason in place of the hint, and cannot be picked.
    pub locked: Option<Signal<String>>,
    /// Why nobody else would get this choice: "you're a hothead".
    pub only: Option<engine::Text>,
}

pub fn reduced_motion() -> bool {
    #[cfg(feature = "hydrate")]
    return web_sys::window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|m| m.matches());
    #[cfg(not(feature = "hydrate"))]
    false
}

/// A character slams in, says their piece, and waits for an answer.
#[component]
pub fn Stage(
    speaker: Option<&'static str>,
    title: Signal<String>,
    body: Signal<String>,
    choices: Vec<StageChoice>,
    on_pick: Callback<usize>,
    lang: RwSignal<Lang>,
    #[prop(optional)] fill: Option<Callback<String, String>>,
    /// The place behind the speaker: a picture's name in `/scenes`.
    #[prop(optional_no_strip)]
    scene: Option<&'static str>,
    /// The year, for a face that ages with the story.
    #[prop(default = engine::START_YEAR)]
    year: i32,
    /// The first time this person speaks: they are introduced.
    #[prop(optional)]
    new_face: bool,
    /// Cash on hand while the first rent is still missing.
    #[prop(optional_no_strip)]
    rent: Option<i64>,
) -> impl IntoView {
    let member = speaker.and_then(cast::find);
    let face = member.and_then(|m| m.src_in(year));
    let solo = face.is_none();
    let typed = RwSignal::new(0usize);
    let leaving = RwSignal::new(false);
    let len = Memo::new(move |_| body.with(|b| b.chars().count()));
    let done = Memo::new(move |_| typed.get() >= len.get());
    let count = choices.len();
    let locked = StoredValue::new(
        choices
            .iter()
            .map(|c| c.locked.is_some())
            .collect::<Vec<_>>(),
    );

    let timer = StoredValue::new(None::<IntervalHandle>);
    Effect::new(move |_| {
        if reduced_motion() {
            typed.set(usize::MAX);
            return;
        }
        let h = set_interval_with_handle(
            move || {
                typed.update(|n| *n = n.saturating_add(2));
                if typed.get_untracked() >= len.get_untracked()
                    && let Some(h) = timer.get_value()
                {
                    h.clear();
                }
            },
            Duration::from_millis(18),
        )
        .ok();
        timer.set_value(h);
    });
    on_cleanup(move || {
        if let Some(Some(h)) = timer.try_get_value() {
            h.clear();
        }
    });

    let pick = move |i: usize| {
        if leaving.get_untracked() || locked.with_value(|l| l.get(i).copied().unwrap_or(false)) {
            return;
        }
        leaving.set(true);
        // The stage may be gone by the time these fire (a fast double tap, or the parent moved on).
        set_timeout(
            move || {
                on_pick.try_run(i);
            },
            Duration::from_millis(300),
        );
        set_timeout(
            move || {
                leaving.try_set(false);
            },
            Duration::from_millis(2600),
        );
    };
    let skip = move || typed.set(usize::MAX);

    let keys = window_event_listener(leptos::ev::keydown, move |ev| {
        let key = ev.key();
        if !done.get_untracked() {
            if key == " " || key == "Enter" {
                ev.prevent_default();
                skip();
            }
        } else if let Some(n) = key
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=count).contains(n))
        {
            pick(n - 1);
        }
    });
    on_cleanup(move || keys.remove());

    let met = member
        .and_then(|m| cast::introduction(m.id))
        .filter(|_| new_face);
    let role = move || {
        member.map(|m| {
            let l = lang.get();
            let r = met
                .map_or_else(|| m.role(l), |(en, fr)| l.of(en, fr))
                .to_string();
            fill.map_or(r.clone(), |f| f.run(r))
        })
    };

    view! {
        <div class="stage" class:leaving=leaving class:solo=solo class:placed=scene.is_some()
            role="dialog" aria-modal="true" aria-labelledby="stage-title">
            {scene.map(|s| view! { <img class="stage-scene" src=format!("/scenes/{s}.webp") alt="" decoding="async"/> })}
            <div class="stage-wash"></div>
            {scene.is_none().then(|| view! { <div class="stage-band"></div><div class="stage-burst"></div> })}
            {face.map(|src| view! { <img class="stage-face" src=src alt=""/> })}
            {member.map(|m| view! {
                <div class="stage-name" class:first=met.is_some()>
                    {met.map(|_| view! { <i class="new-face">{move || lang.get().of("New face", "Nouvelle tête")}</i> })}
                    <b>{move || m.name(lang.get())}</b>
                    <span>{role}</span>
                </div>
            })}
            <section class="stage-card" on:click=move |_| skip()>
                {rent.map(|cash| view! { <RentJar cash lang/> })}
                <h2 id="stage-title">{title}</h2>
                <p class="sr-only">{body}</p>
                <p class="typed" aria-hidden="true">
                    {move || body.with(|b| b.chars().take(typed.get()).collect::<String>())}
                    <i class="caret" class:gone=done></i>
                    <span class="ghost">{move || body.with(|b| b.chars().skip(typed.get()).collect::<String>())}</span>
                </p>
                <div class="choices" class:ready=done>
                    {choices.into_iter().enumerate().map(|(i, c)| view! {
                        <button style=format!("--i: {i}") disabled={ let off = c.locked.is_some(); move || off || !done.get() }
                            class:locked=c.locked.is_some()
                            on:click=move |ev| { ev.stop_propagation(); pick(i); }>
                            <kbd>{i + 1}</kbd>
                            {(!c.faces.is_empty()).then(|| view! {
                                <span class="faces">
                                    {c.faces.iter().filter_map(|f| cast::find(f)?.src()).map(|src| view! { <img src=src alt=""/> }).collect_view()}
                                </span>
                            })}
                            <span class="txt">{c.only.map(|w| move || crate::powers::only_tag(lang.get(), &w))}<b>{c.label}</b><small>{move || c.locked.map_or_else(|| c.hint.get(), |w| w.get())}</small></span>
                        </button>
                    }).collect_view()}
                </div>
                <p class="skip" class:gone=done>{move || t(lang.get(), Key::Skip)}</p>
            </section>
        </div>
    }
}

/// What the first rent lacks.
const RENT: i64 = 80;

/// The first goal of the game, in dollars: what is in the jar on Friday.
#[component]
fn RentJar(cash: i64, lang: RwSignal<Lang>) -> impl IntoView {
    let full = (cash.clamp(0, RENT) * 100 / RENT).to_string();
    view! {
        <p class="rent-jar" class:full={cash >= RENT}>
            <span>{move || lang.get().of("Rent, due Friday", "Loyer, pour vendredi")}</span>
            <i aria-hidden="true" style=format!("--full: {full}%")></i>
            <b>{move || lang.get().of("${n} of $80", "{n} $ sur 80 $").replace("{n}", &cash.clamp(0, RENT).to_string())}</b>
        </p>
    }
}

#[component]
pub fn SituationStage(
    s: Situation,
    /// Cash on hand: choices that cost more are shown but locked.
    cash: i64,
    /// One per choice; choices from another life stay out of sight.
    doors: Vec<Door>,
    /// One per choice: why it is only for this player, if it is.
    only: Vec<Option<engine::Text>>,
    year: i32,
    /// Whether whoever speaks has never spoken to the player before.
    new_face: bool,
    fill: Callback<String, String>,
    lang: RwSignal<Lang>,
    on_choose: Callback<(String, usize)>,
) -> impl IntoView {
    let text =
        move |x: engine::Text| Signal::derive(move || fill.run(lang.get().pick(&x).to_string()));
    let speaker = s.speaker.as_deref().and_then(cast::find).map(|m| m.id);
    let choices = s
        .choices
        .iter()
        .enumerate()
        .map(|(i, c)| (i, doors.get(i).copied().unwrap_or(Door::Open), c))
        .filter(|(_, door, _)| *door != Door::Hidden)
        .map(|(i, door, c)| {
            let cost = c.cost;
            StageChoice {
                label: text(c.label.clone()),
                hint: text(c.hint.clone()),
                faces: c.faces.clone(),
                only: only.get(i).cloned().flatten(),
                locked: (cash < cost || door == Door::Nerves).then(|| {
                    Signal::derive(move || {
                        let l = lang.get();
                        if cash < cost {
                            l.of("Needs ${n} on hand.", "Il faut {n} $ en poche.")
                                .replace("{n}", &cost.to_string())
                        } else {
                            l.of(
                                "Your nerves won't hold for this. Rest first.",
                                "Tes nerfs ne tiendront pas. Repose-toi d'abord.",
                            )
                            .into()
                        }
                    })
                }),
            }
        })
        .collect();
    // The buttons on screen, back to the storylet's own numbering.
    let real: Vec<usize> = (0..s.choices.len())
        .filter(|i| doors.get(*i) != Some(&Door::Hidden))
        .collect();
    let id = s.id.clone();
    let rent = (engine::FIRST_NIGHT.iter())
        .position(|c| *c == s.id)
        .filter(|i| (1..=5).contains(i))
        .map(|_| cash);
    view! {
        <Stage speaker title=text(s.title.clone()) body=text(s.body.clone()) choices lang fill
            scene=engine::scene(&s.id) year new_face rent
            on_pick=Callback::new(move |i: usize| if let Some(n) = real.get(i) { on_choose.run((id.clone(), *n)) })/>
    }
}

/// The front page spins in: who died, and why it matters on the player's street.
#[component]
pub fn Intro(lang: RwSignal<Lang>, on_done: Callback<()>) -> impl IntoView {
    let tx = move |k: Key| move || t(lang.get(), k);
    view! {
        <div class="extra" on:click=move |_| on_done.run(())>
            <div class="extra-paper">
                <span class="extra-kicker">{tx(Key::Extra)}</span>
                <div class="extra-mast">"The Daily Ledger"</div>
                <h1>{tx(Key::Headline)}</h1>
                <p>{tx(Key::Deck)}</p>
                <button type="button" class="primary">{tx(Key::IntroGo)}</button>
            </div>
        </div>
    }
}

/// A result, said out loud by someone from the block.
#[component]
pub fn Callout(
    speaker: &'static str,
    text: String,
    tone: Tone,
    lang: RwSignal<Lang>,
    /// How long it stays, in milliseconds; the bar under it drains over that time.
    life: u64,
    /// A tap closes it early.
    on_close: Callback<()>,
) -> impl IntoView {
    let member = cast::find(speaker);
    let tone = match tone {
        Tone::Good => "good",
        Tone::Bad => "bad",
        Tone::Plain => "plain",
    };
    view! {
        <div class=format!("callout {tone}") style=format!("--life: {life}ms")>
            {member.and_then(|m| m.src()).map(|src| view! { <img class="callout-face" src=src alt=""/> })}
            <div class="callout-bubble" on:click=move |_| on_close.run(())>
                {member.map(|m| view! { <b>{move || m.name(lang.get())}</b> })}
                <p>{text}</p>
            </div>
        </div>
    }
}

/// Before anything else: which edition of the paper you read.
#[component]
pub fn LangPick(suggested: Lang, on_pick: Callback<Lang>) -> impl IntoView {
    let picked = RwSignal::new(None::<Lang>);
    let pick = move |l: Lang| {
        if picked.get_untracked().is_some() {
            return;
        }
        picked.set(Some(l));
        set_timeout(move || on_pick.run(l), Duration::from_millis(420));
    };
    let keys = window_event_listener(leptos::ev::keydown, move |ev| match ev.key().as_str() {
        "1" | "e" | "E" => pick(Lang::En),
        "2" | "f" | "F" => pick(Lang::Fr),
        _ => {}
    });
    on_cleanup(move || keys.remove());

    let edition =
        move |l: Lang, n: u8, name: &'static str, line: &'static str, kicker: &'static str| {
            view! {
                <button
                    class="edition"
                    data-focus=(suggested == l).then_some("")
                    class:suggested=suggested == l
                    class:chosen=move || picked.get() == Some(l)
                    class:dropped=move || picked.get().is_some_and(|p| p != l)
                    on:click=move |_| pick(l)
                >
                    <span class="edition-key">{n}</span>
                    <span class="edition-kicker">{kicker}</span>
                    <span class="edition-mast">"The Daily Ledger"</span>
                    <span class="edition-name">{name}</span>
                    <span class="edition-line">{line}</span>
                </button>
            }
        };

    view! {
        <div class="langpick" role="dialog" aria-modal="true" aria-label="Language · Langue">
            <h1>"Pick your edition" <span>"Choisis ton édition"</span></h1>
            <div class="editions">
                {edition(Lang::En, 1, "English edition", "Read the streets in English.", "Extra! Extra!")}
                {edition(Lang::Fr, 2, "Édition française", "Lis la rue en français.", "Édition spéciale !")}
            </div>
            <p class="langpick-note">"You can switch later · Tu pourras changer plus tard"</p>
        </div>
    }
}
