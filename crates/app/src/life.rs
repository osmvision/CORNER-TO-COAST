//! Growing up: the life panel (age, stage, body and mind), the button that moves time, and the
//! big cards a life brings: promotions, the year in the paper, an heir, the end.
//!
//! Phone first: every card is one column with large buttons, and nothing needs hover.

use std::time::Duration;

use engine::{Fall, Forebear, HeirKind, PORTRAITS, Player, Skip, Stage, Text, YearReport};
use leptos::prelude::*;

use crate::PlayerView;
use crate::cast;
use crate::i18n::{self, Lang};

/// The moves a life card can ask for; the server checks each one.
#[derive(Clone, Debug, PartialEq)]
pub enum Move {
    /// One turn: a week, or a year in old age.
    Turn,
    /// Out of town until something needs the player; from a cell, on to what happens next.
    Skip,
    Promote,
    Stay,
    Retire,
    /// The heir's gender and portrait.
    Heir(String, String),
}

type Me = RwSignal<Option<PlayerView>>;
type Fill = Callback<String, String>;

/// Age, stage, the three life gauges, traits and family, at the top of the player's file.
#[component]
pub fn LifePanel(me: Me, lang: RwSignal<Lang>, fill: Fill) -> impl IntoView {
    move || {
        let l = lang.get();
        me.with(|m| {
            let m = m.as_ref()?;
            let life = &m.player.life;
            let stage = fill.run(l.pick(&engine::stage_name(life.stage)).to_string());
            let age = l.of("{n} years old", "{n} ans").replace("{n}", &life.age.to_string());
            let line = (life.generation > 1).then(|| {
                l.of("Generation {n}", "Génération {n}")
                    .replace("{n}", &life.generation.to_string())
            });
            let gauges = [
                (l.of("Health", "Santé"), "health", life.health, 25),
                (l.of("Nerve", "Nerfs"), "nerve", life.nerve, 20),
                (l.of("Heart", "Cœur"), "heart", life.heart, 20),
            ]
            .map(|(name, class, n, low)| {
                view! {
                    <div class=format!("gauge gauge-{class}") class:low={n < low}>
                        <span>{name}</span>
                        <span class="gauge-bar" aria-hidden="true"><i style=format!("width: {n}%")></i></span>
                        <b>{n}</b>
                    </div>
                }
            })
            .collect_view();
            let traits = life
                .traits
                .iter()
                .map(|t| view! { <li>{fill.run(trait_word(l, t).to_string())}</li> })
                .collect_view();
            let now = m.tick;
            let children = life
                .children
                .iter()
                .map(|c| {
                    let age = c.age(now);
                    let age = l.of("{n} y/o", "{n} ans").replace("{n}", &age.to_string());
                    view! { <li class="kid">{format!("{} · {age}", c.name)}</li> }
                })
                .collect_view();
            let inside = life.prison_until.map(|t| {
                let weeks = t.saturating_sub(now).div_ceil(engine::TICKS_PER_WEEK).max(1);
                l.of(
                    "Inside for {n} more weeks. The street goes on without you.",
                    "En prison encore {n} semaines. La rue continue sans toi.",
                )
                .replace("{n}", &weeks.to_string())
            });
            let hurt = (life.health < 25 && inside.is_none()).then(|| {
                l.of(
                    "Too hurt to work. Lie low, or call the doctor from Pops' store.",
                    "Trop mal en point pour bosser. Fais-toi oublier, ou appelle le médecin chez Pops.",
                )
            });
            Some(view! {
                <div class="lifebox">
                    <p class="life-age"><b>{age}</b><span>{stage}</span>{line.map(|g| view! { <em>{g}</em> })}</p>
                    <div class="gauges">{gauges}</div>
                    <ul class="life-tags">{traits}{children}</ul>
                    {inside.map(|t| view! { <p class="threat"><b>"!"</b>{t}</p> })}
                    {hurt.map(|t| view! { <p class="threat"><b>"!"</b>{t}</p> })}
                </div>
            })
        })
    }
}

fn trait_word(l: Lang, t: &str) -> &str {
    match t {
        "Hothead" => l.of("Hothead", "Tête brûlée"),
        "Careful" => l.of("Careful", "Prudent[|e]"),
        "Charmer" => l.of("Charmer", "[Charmeur|Charmeuse]"),
        "Bookish" => l.of("Bookish", "Intello"),
        "Loyal" => l.of("Loyal", "Loyal[|e]"),
        "Greedy" => l.of("Greedy", "Avide"),
        "Pious" => l.of("Pious", "[Pieux|Pieuse]"),
        "Cold" => l.of("Cold", "Froid[|e]"),
        other => other,
    }
}

/// Old age only: the way out of the game while still alive. Asked twice, it ends the story.
#[component]
pub fn RetireButton(
    me: Me,
    lang: RwSignal<Lang>,
    busy: RwSignal<bool>,
    on_move: Callback<Move>,
) -> impl IntoView {
    let retiring = RwSignal::new(false);
    let old = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref().is_some_and(|m| {
                !m.first_night && m.ending.is_none() && m.player.life.stage == Stage::LastChapter
            })
        })
    });
    move || {
        old.get().then(|| view! {
            <div class="sleep">
                <button type="button" class="retire" class:asking=move || retiring.get() disabled=move || busy.get()
                    on:click=move |_| if retiring.get_untracked() { on_move.run(Move::Retire) } else { retiring.set(true) }>
                    {move || if retiring.get() {
                        lang.get().of("Sure? This ends the story", "Sûr ? L'histoire se termine ici")
                    } else {
                        lang.get().of("Retire for good", "Prendre ta retraite")
                    }}
                </button>
            </div>
        })
    }
}

/// The deal of a week out of town in a few signs, the ones that would change something today:
/// heat and health with the marks of the resource bar, then the take.
fn away_deal(p: &Player) -> Vec<(&'static str, String)> {
    let hurt = p.life.health < 100 || p.crew.iter().any(|m| m.hurt || m.weak > 0);
    let paid = p.weekly_take() + p.empire.take > 0;
    [
        (p.heat > 0).then(|| ("gain", format!("▲−{}", p.heat.min(engine::AWAY_COOL)))),
        hurt.then(|| ("gain", format!("✚+{}", engine::AWAY_HEAL))),
        paid.then(|| ("cost", format!("$−{}%", 100 - engine::AWAY_TAKE))),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The two ways to let time run, always within thumb's reach: end the week and keep the momentum,
/// or leave town until somebody needs you. At first, in a cell and in old age there is only one.
#[component]
pub fn TimeBar(
    me: Me,
    lang: RwSignal<Lang>,
    busy: RwSignal<bool>,
    on_move: Callback<Move>,
    show_end: RwSignal<bool>,
) -> impl IntoView {
    move || {
        let l = lang.get();
        me.with(|m| {
            let p = &m.as_ref().filter(|m| !m.first_night)?.player;
            let old = p.life.stage == Stage::LastChapter;
            let (over, inside) = (p.campaign_over(), p.in_prison());
            let label = if over {
                l.of("Last page", "Dernière page")
            } else if old {
                l.of("Live a year", "Vivre une année")
            } else if inside {
                l.of("Do your time", "Purger ta peine")
            } else {
                l.of("End the week", "Finir la semaine")
            };
            let kept = p.kept_energy();
            let keep = (kept > 0 && !over).then(|| {
                let aria = l
                    .of("{n} energy kept for next week", "{n} d'énergie gardée pour la semaine prochaine")
                    .replace("{n}", &kept.to_string());
                view! {
                    <small aria-hidden="true">{l.of("keep", "garde")}" "{kept}<i>"⚡"</i></small>
                    <span class="sr-only">", "{aria}</span>
                }
            });
            let leave = p.can_leave().then(|| {
                let signs = away_deal(p)
                    .into_iter()
                    .map(|(class, text)| view! { <span class=class>{text}</span> })
                    .collect_view();
                view! {
                    <button type="button" class="skip-btn" disabled=move || busy.get()
                        aria-label=l.of(
                            "Leave town until somebody needs you. Each week: heat goes down, you and the wounded heal faster, but the take is smaller, respect slips a little and no energy is kept.",
                            "Se mettre au vert jusqu'à ce qu'on ait besoin de toi. Chaque semaine : la pression baisse, toi et les blessés guérissez plus vite, mais la recette est plus petite, le respect baisse un peu et aucune énergie n'est gardée.",
                        )
                        on:click=move |_| on_move.run(Move::Skip)>
                        {l.of("Leave town", "Se mettre au vert")}
                        <small>{signs}</small>
                    </button>
                }
            });
            let urgent = p.hustle == 0 || old || over || inside;
            Some(view! {
                <div class="time-bar">
                    {leave}
                    <button type="button" class="week-btn" class:urgent=urgent disabled=move || busy.get()
                        on:click=move |_| if over {
                            show_end.set(true)
                        } else {
                            on_move.run(if inside && !old { Move::Skip } else { Move::Turn })
                        }>
                        {label}
                        {keep}
                    </button>
                </div>
            })
        })
    }
}

/// Weeks that just went by, and what to do once they have been shown.
#[derive(Clone)]
pub struct Passing {
    pub skip: Skip,
    /// The tick it all stopped on.
    pub tick: u64,
    pub then: Callback<()>,
}

/// How long one calendar page stays before it falls, in milliseconds, and the last one.
fn page_time(weeks: usize) -> u64 {
    (2_600 / weeks.max(1) as u64).clamp(100, 420)
}
const LAST_PAGE: u64 = 700;

/// The pages of the calendar fall one by one, each with the running total. A tap or a key ends it.
#[component]
pub fn WeeksGoBy(passing: RwSignal<Option<Passing>>, lang: RwSignal<Lang>) -> impl IntoView {
    let end = move || {
        if let Some(p) = passing.try_update(Option::take).flatten() {
            p.then.run(());
        }
    };
    move || {
        let p = passing.get()?;
        let l = lang.get_untracked();
        let n = p.skip.weeks.len();
        let step = page_time(n);
        let timer =
            set_timeout_with_handle(end, Duration::from_millis(step * n as u64 + LAST_PAGE)).ok();
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            ev.prevent_default();
            end();
        });
        on_cleanup(move || {
            if let Some(t) = timer {
                t.clear();
            }
            keys.remove();
        });
        let pages = p.skip.weeks.iter().enumerate().map(|(i, w)| {
            let left = (n - 1 - i) as u64;
            let d = engine::date_at(p.tick.saturating_sub(left * engine::TICKS_PER_WEEK));
            let falls = (left > 0).then(|| format!("animation-delay: {}ms", step * (i as u64 + 1)));
            view! {
                <div class="cal-page" class:falls={left > 0}
                    style=format!("z-index: {left}; {}", falls.unwrap_or_default())>
                    <span>{i18n::month_year(l, d.month, d.year)}</span>
                    <b>{d.day}</b>
                    <em>{i18n::gain(l, w.cash)}</em>
                    <em>"▲ "{i18n::signed(w.heat)}</em>
                </div>
            }
        });
        Some(view! {
            <button type="button" class="weeks-by" aria-label=l.of("Go on", "Continuer") on:click=move |_| end()>
                <span class="cal" aria-hidden="true">{pages.collect_view()}</span>
            </button>
        })
    }
}

/// What a life puts in front of the player, most important first: who carries the name, the end,
/// the year in the paper, a promotion.
#[component]
pub fn LifeCards(
    me: Me,
    lang: RwSignal<Lang>,
    fill: Fill,
    /// The year just printed, until the player turns the page.
    year: RwSignal<Option<YearReport>>,
    show_end: RwSignal<bool>,
    show_lives: RwSignal<bool>,
    busy: RwSignal<bool>,
    on_move: Callback<Move>,
) -> impl IntoView {
    let handover = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()?
                .player
                .life
                .succession
                .clone()
                .filter(|s| s.took_over)
        })
    });
    let ended = Memo::new(move |_| me.with(|m| m.as_ref().is_some_and(|m| m.ending.is_some())));
    let offer = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()
                .filter(|m| m.situation.is_none())
                .and_then(|m| Some((m.player.life.promotion?, m.player.offer_line())))
        })
    });
    // The last page opens by itself once.
    Effect::new(move |was: Option<bool>| {
        let now = ended.get();
        if now && was != Some(true) {
            show_end.set(true);
        }
        now
    });
    move || {
        if handover.with(Option::is_some) {
            return Some(view! { <HeirCard me lang fill busy on_move/> }.into_any());
        }
        if ended.get() {
            return show_end
                .get()
                .then(|| view! { <EndPage me lang fill show_end show_lives/> }.into_any());
        }
        if let Some(y) = year.get() {
            return Some(view! { <YearCard y lang fill year/> }.into_any());
        }
        offer.get().map(|(stage, why)| {
            view! { <PromotionCard stage why lang fill busy on_move/> }.into_any()
        })
    }
}

#[component]
fn PromotionCard(
    stage: Stage,
    /// Why it is on offer: see `Player::offer_line`.
    why: Text,
    lang: RwSignal<Lang>,
    fill: Fill,
    busy: RwSignal<bool>,
    on_move: Callback<Move>,
) -> impl IntoView {
    let say = move |x: Text| move || fill.run(lang.get().pick(&x).to_string());
    view! {
        <div class="life-backdrop">
            <section class="life-card" role="dialog" aria-modal="true" aria-labelledby="promo-title">
                <p class="kicker">{move || lang.get().of("Your next step", "La marche suivante")}</p>
                <h2 id="promo-title">{say(engine::stage_name(stage))}</h2>
                <p>{say(why)}</p>
                <p class="goal"><span>{move || lang.get().of("Your new goal", "Ton nouvel objectif")}</span>{say(engine::stage_goal(stage))}</p>
                <div class="life-choices">
                    <button class="go" disabled=move || busy.get() on:click=move |_| on_move.run(Move::Promote)>{move || lang.get().of("Go up", "Monter")}</button>
                    <button disabled=move || busy.get() on:click=move |_| on_move.run(Move::Stay)>{move || lang.get().of("Stay where I am", "Rester où j'en suis")}</button>
                </div>
                <small>{move || lang.get().of("If you stay, the offer comes back next year.", "Si tu restes, l'offre reviendra l'an prochain.")}</small>
            </section>
        </div>
    }
}

/// The Year in the Ledger: a birthday and a year's headlines.
#[component]
fn YearCard(
    y: YearReport,
    lang: RwSignal<Lang>,
    fill: Fill,
    year: RwSignal<Option<YearReport>>,
) -> impl IntoView {
    move || {
        let l = lang.get();
        let say = |x: &Text| fill.run(l.pick(x).to_string());
        let signed = |n: i64| {
            if n > 0 {
                format!("+{n}")
            } else {
                n.to_string()
            }
        };
        let headlines = if y.headlines.is_empty() {
            view! { <li>{l.of("A quiet year. They are rare.", "Une année calme. C'est rare.")}</li> }.into_any()
        } else {
            y.headlines
                .iter()
                .map(|h| view! { <li>{say(h)}</li> })
                .collect_view()
                .into_any()
        };
        let people = [
            (l.of("Joined you", "À tes côtés"), &y.joined),
            (l.of("Gone", "Partis"), &y.lost),
        ]
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(
            |(word, names)| view! { <p class="year-people"><b>{word}</b>" "{names.join(", ")}</p> },
        )
        .collect_view();
        view! {
            <div class="life-backdrop">
                <section class="life-card front" role="dialog" aria-modal="true" aria-labelledby="year-title">
                    <p class="masthead">"The Daily Ledger"</p>
                    <h2 id="year-title">{l.of("The year {y}", "L'année {y}").replace("{y}", &y.year.to_string())}</h2>
                    <p class="kicker">{l.of("You turn {n}.", "Tu as {n} ans.").replace("{n}", &(y.age).to_string())}</p>
                    <ol class="year-news">{headlines}</ol>
                    <dl class="year-sums">
                        <div><dt>{l.of("Cash", "Argent")}</dt><dd>{if y.cash < 0 { i18n::money(l, y.cash) } else { format!("+{}", i18n::money(l, y.cash)) }}</dd></div>
                        <div><dt>{l.of("Respect", "Respect")}</dt><dd>{signed(y.respect)}</dd></div>
                        <div><dt>{l.of("Corners", "Coins")}</dt><dd>{signed(y.corners)}</dd></div>
                    </dl>
                    {people}
                    <p class="goal"><span>{l.of("Next year", "L'an prochain")}</span>{say(&y.goal)}</p>
                    <div class="life-choices">
                        <button class="go" on:click=move |_| year.set(None)>{l.of("Turn the page", "Tourner la page")}</button>
                    </div>
                </section>
            </div>
        }
    }
}

/// One line for how a life ended.
fn fall_line(l: Lang, f: &Forebear) -> String {
    match &f.end {
        Fall::Death(_) => l.of("died in {y}", "décès en {y}"),
        Fall::Sentence(_) => l.of("locked up in {y}", "en prison depuis {y}"),
        Fall::Retired => l.of("retired in {y}", "à la retraite en {y}"),
    }
    .replace("{y}", &f.to.to_string())
}

/// Someone takes over the name: what they inherit, and the face the player gives them.
#[component]
fn HeirCard(
    me: Me,
    lang: RwSignal<Lang>,
    fill: Fill,
    busy: RwSignal<bool>,
    on_move: Callback<Move>,
) -> impl IntoView {
    let s = me.with_untracked(|m| m.as_ref().and_then(|m| m.player.life.succession.clone()));
    let old_face = me.with_untracked(|m| {
        m.as_ref()
            .map(|m| m.player.identity.portrait.clone())
            .unwrap_or_default()
    });
    let gender = RwSignal::new("man");
    let portrait = RwSignal::new(
        PORTRAITS
            .into_iter()
            .find(|p| *p != old_face)
            .unwrap_or(PORTRAITS[0]),
    );
    let faces = PORTRAITS
        .into_iter()
        .filter(|p| *p != old_face)
        .map(|p| {
            view! {
                <button type="button" class="heir-face" aria-label=move || i18n::face(lang.get(), p) aria-pressed=move || (portrait.get() == p).to_string()
                    on:click=move |_| portrait.set(p)>
                    <img src=format!("/cast/{p}.webp") alt=""/>
                </button>
            }
        })
        .collect_view();
    let genders = [
        ("man", "Man", "Homme"),
        ("woman", "Woman", "Femme"),
        ("nonbinary", "Non-binary", "Non binaire"),
    ]
    .map(|(id, en, fr)| {
        view! {
            <button type="button" aria-pressed=move || (gender.get() == id).to_string() on:click=move |_| gender.set(id)>
                {move || lang.get().of(en, fr)}
            </button>
        }
    })
    .collect_view();
    s.map(|s| {
        let heir = StoredValue::new(s.heir.clone());
        let story = move || {
            let l = lang.get();
            let who = match s.kind {
                HeirKind::Child => l.of(
                    "{heir} is {n}, and grew up watching you.",
                    "{heir} a {n} ans, et a grandi en te regardant faire.",
                ),
                HeirKind::Robin => l.of(
                    "Robin is {n}. Nobody else has the name.",
                    "Robin a {n} ans. Personne d'autre ne porte le nom.",
                ),
                HeirKind::Protege => l.of(
                    "{heir} stood by you. That counts as family here.",
                    "{heir} a toujours tenu bon à tes côtés. Ici, ça vaut la famille.",
                ),
                HeirKind::YoungChild => l.of(
                    "{heir} was too young. {regent} held the block until {heir} turned {n}.",
                    "{heir} était trop jeune. {regent} a tenu le quartier jusqu'à ses {n} ans.",
                ),
            };
            let regent = match s.regent.as_deref() {
                // The engine's word for a regent when no crew is left.
                Some("your mother") => l.of("Your mother", "Ta mère"),
                Some(name) => name,
                None => "Pops",
            };
            who.replace("{heir}", &s.heir)
                .replace("{regent}", regent)
                .replace("{n}", &s.age.to_string())
        };
        let f = s.forebear.clone();
        let summary = f.summary.clone();
        let (before, cash, respect) = (s.cash_before, s.cash, s.respect);
        let (kept, lost) = (s.corners_kept, s.corners_lost);
        let enemies = s
            .enemies
            .iter()
            .filter_map(|(id, _)| cast::find(id))
            .collect::<Vec<_>>();
        let enemies = StoredValue::new(enemies);
        let has_enemies = enemies.with_value(|e| !e.is_empty());
        view! {
            <div class="life-backdrop">
                <section class="life-card front mourning" role="dialog" aria-modal="true" aria-labelledby="heir-title">
                    <p class="masthead">"The Daily Ledger"</p>
                    <h2 id="heir-title">{move || lang.get().of("The name carries on", "Le nom continue")}</h2>
                    <p class="kicker">{move || format!("{}, {}", f.name, fall_line(lang.get(), &f))}</p>
                    <p>{move || fill.run(lang.get().pick(&summary).to_string())}</p>
                    <p><b>{story}</b></p>
                    <ul class="heir-gets">
                        <li>{move || lang.get().of("{a} left of {b}", "{a} sur {b}").replace("{a}", &i18n::money(lang.get(), cash)).replace("{b}", &i18n::money(lang.get(), before))}</li>
                        <li>{move || lang.get().of("{n} corners kept, {m} lost", "{n} coins gardés, {m} perdus").replace("{n}", &kept.to_string()).replace("{m}", &lost.to_string())}</li>
                        <li>{move || format!("{} {respect}", lang.get().of("Respect", "Respect"))}</li>
                        {has_enemies.then(|| view! {
                            <li>{move || {
                                let l = lang.get();
                                let names = enemies.with_value(|e| e.iter().map(|m| m.name(l)).collect::<Vec<_>>().join(", "));
                                format!("{} {names}", l.of("Enemies who remember:", "Des ennemis qui se souviennent :"))
                            }}</li>
                        })}
                    </ul>
                    <p class="kicker">{move || lang.get().of("Who is {heir}?", "Qui est {heir} ?").replace("{heir}", &heir.get_value())}</p>
                    <div class="heir-genders">{genders}</div>
                    <div class="heir-faces">{faces}</div>
                    <div class="life-choices">
                        <button class="go" disabled=move || busy.get()
                            on:click=move |_| on_move.run(Move::Heir(gender.get_untracked().into(), portrait.get_untracked().into()))>
                            {move || lang.get().of("Play as {heir}", "Incarner {heir}").replace("{heir}", &heir.get_value())}
                        </button>
                    </div>
                </section>
            </div>
        }
    })
}

/// The last front page: the ending, what became of everyone, and the line of people who held
/// the name.
#[component]
fn EndPage(
    me: Me,
    lang: RwSignal<Lang>,
    fill: Fill,
    show_end: RwSignal<bool>,
    show_lives: RwSignal<bool>,
) -> impl IntoView {
    let new_life = move |_| {
        show_end.set(false);
        show_lives.set(true);
    };
    view! {
        <div class="life-backdrop">
            <section class="life-card front ending" role="dialog" aria-modal="true" aria-labelledby="end-title">
                <p class="masthead">"The Daily Ledger"</p>
                {move || {
                    let l = lang.get();
                    let say = |x: &Text| fill.run(l.pick(x).to_string());
                    me.with(|m| {
                        let m = m.as_ref()?;
                        let e = m.ending.as_ref()?;
                        let life = &m.player.life;
                        let who = format!(
                            "{} · {} · {}",
                            m.player.name,
                            l.of("{n} years old", "{n} ans").replace("{n}", &life.age.to_string()),
                            life.year,
                        );
                        let epilogue = e
                            .epilogue
                            .iter()
                            .map(|x| view! { <li>{say(x)}</li> })
                            .collect_view();
                        let after = life
                            .afterword
                            .iter()
                            .map(|x| view! { <li>{say(x)}</li> })
                            .collect_view();
                        let line = life
                            .lineage
                            .iter()
                            .map(|f| view! { <li><b>{f.name.clone()}</b>{format!(" · {}–{} · {}", f.from, f.to, fall_line(l, f))}</li> })
                            .collect_view();
                        let next = life.succession.as_ref().filter(|s| !s.took_over).map(|s| {
                            l.of("{heir} carries the name now.", "{heir} porte le nom, maintenant.")
                                .replace("{heir}", &s.heir)
                        });
                        Some(view! {
                            <h2 id="end-title">{say(&e.title)}</h2>
                            <p class="kicker">{who}</p>
                            <p>{say(&e.body)}</p>
                            <ul class="epilogue">{epilogue}{next.map(|n| view! { <li>{n}</li> })}</ul>
                            {(!life.afterword.is_empty()).then(|| view! {
                                <h3>{l.of("What stayed behind", "Ce qui reste")}</h3>
                                <ul class="epilogue">{after}</ul>
                            })}
                            {(!life.lineage.is_empty()).then(|| view! {
                                <h3>{l.of("The line", "La lignée")}</h3>
                                <ul class="lineage">{line}</ul>
                            })}
                        })
                    })
                }}
                <div class="life-choices">
                    <button class="go" on:click=new_life>{move || lang.get().of("Start another life", "Commencer une autre vie")}</button>
                    <button on:click=move |_| show_end.set(false)>{move || lang.get().of("Look at the city one last time", "Regarder la ville une dernière fois")}</button>
                </div>
            </section>
        </div>
    }
}
