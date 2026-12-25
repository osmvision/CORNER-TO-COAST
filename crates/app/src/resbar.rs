//! The strip under the masthead: the five numbers that drive the game, big enough to read in one
//! glance. Money, respect with the climb to the next rank, energy as a row of lightning cells,
//! pressure in three steps, and the ground held.
//!
//! Every change is seen where it happens: a tag on the cell says by how much, the number bumps,
//! spent cells break and refilled ones light up one by one. If a card or a sheet covers the strip,
//! that waits until the player can see it; the numbers themselves are always the true ones.
//!
//! Phone first: two rows of cells, a tap on a cell says what it is and how to change it.

use std::time::Duration;

use engine::{Player, Stage, titles};
use leptos::prelude::*;

use crate::PlayerView;
use crate::cutin::reduced_motion;
use crate::i18n::{Key, Lang, money, t};

const CASH: usize = 0;
const RESPECT: usize = 1;
const ENERGY: usize = 2;
const HEAT: usize = 3;
const GROUND: usize = 4;

/// How long a change stays on its cell, and an explanation under the strip.
const POP: Duration = Duration::from_millis(1700);
const TIP: Duration = Duration::from_millis(9000);

/// From here the police keep an eye on the player.
const WATCHED: u8 = 35;

/// A change on show. `n` tells it apart from the one before, so its movement starts again.
#[derive(Clone, Copy, PartialEq)]
struct Pop {
    n: u32,
    by: i64,
}

/// What the strip compares from one answer of the server to the next.
#[derive(Clone, PartialEq)]
struct Tally {
    who: String,
    cities: i64,
    corners: i64,
    now: [i64; 5],
}

impl Tally {
    fn of(p: &Player) -> Self {
        let (cities, corners) = (p.empire.holds.len() as i64, i64::from(p.corners));
        // Once a city is won, cities are what counts.
        let ground = if cities > 0 { cities } else { corners };
        Self {
            who: format!("{}/{}", p.name, p.identity.portrait),
            cities,
            corners,
            now: [
                p.cash,
                p.respect.into(),
                p.hustle.into(),
                p.heat.into(),
                ground,
            ],
        }
    }

    fn since(&self, was: &Self) -> [i64; 5] {
        // Another life, or the heir's: nothing changed, somebody else is here.
        if self.who != was.who {
            return [0; 5];
        }
        let mut by = [0, 1, 2, 3, 4].map(|i| self.now[i] - was.now[i]);
        by[GROUND] = match self.cities - was.cities {
            0 if self.cities == 0 => self.corners - was.corners,
            n => n,
        };
        by
    }
}

#[derive(Clone, Copy)]
struct Strip {
    root: NodeRef<leptos::html::Section>,
    pops: [RwSignal<Option<Pop>>; 5],
    /// Changes nobody has seen yet.
    held: StoredValue<[i64; 5]>,
    waiting: StoredValue<bool>,
    /// Changes shown so far, cell by cell.
    count: StoredValue<[u32; 5]>,
}

impl Strip {
    /// Whether something lies over the strip right now.
    fn covered(self) -> bool {
        #[cfg(feature = "hydrate")]
        {
            let Some(root) = self.root.try_get_untracked().flatten() else {
                return true;
            };
            let r = root.get_bounding_client_rect();
            let (x, y) = (r.left() + r.width() / 2.0, r.top() + r.height() / 2.0);
            let over = document().element_from_point(x as f32, y as f32);
            over.is_none_or(|e| !root.contains(Some(&e)))
        }
        #[cfg(not(feature = "hydrate"))]
        true
    }

    fn show(self) {
        // The strip left the page.
        if self.held.try_get_value().is_none() {
            return;
        }
        if self.covered() {
            set_timeout(move || self.show(), Duration::from_millis(250));
            return;
        }
        self.waiting.set_value(false);
        let held = self.held.get_value();
        self.held.set_value([0; 5]);
        for (i, (pop, by)) in self.pops.into_iter().zip(held).enumerate() {
            if by == 0 {
                continue;
            }
            let n = self.count.get_value()[i] + 1;
            self.count.update_value(|c| c[i] = n);
            // Two in a row add up on the same tag.
            let by = by + pop.get_untracked().map_or(0, |p| p.by);
            pop.set((by != 0).then_some(Pop { n, by }));
            set_timeout(
                move || {
                    if pop.try_get_untracked().flatten().is_some_and(|p| p.n == n) {
                        pop.set(None);
                    }
                },
                POP,
            );
        }
        if held[ENERGY] > 0 {
            crate::sound::fx::cue("energy");
        }
        if held[RESPECT] > 0 {
            crate::sound::fx::cue("respect");
        }
    }
}

/// The number on screen, on its way to the true one.
fn counting(value: Memo<i64>) -> RwSignal<i64> {
    const STEPS: i32 = 20;
    let shown = RwSignal::new(value.get_untracked());
    let timer = StoredValue::new(None::<IntervalHandle>);
    let stop = move || {
        if let Some(Some(h)) = timer.try_get_value() {
            h.clear();
        }
    };
    Effect::new(move |was: Option<i64>| {
        let to = value.get();
        if was.is_some_and(|w| w != to) {
            stop();
            let from = shown.get_untracked();
            if reduced_motion() {
                shown.set(to);
                return to;
            }
            let step = StoredValue::new(0);
            let h = set_interval_with_handle(
                move || {
                    let k = step.get_value() + 1;
                    step.set_value(k);
                    let e = 1.0 - (1.0 - f64::from(k) / f64::from(STEPS)).powi(3);
                    shown.set(from + ((to - from) as f64 * e).round() as i64);
                    if k >= STEPS {
                        stop();
                    }
                },
                Duration::from_millis(30),
            );
            timer.set_value(h.ok());
        }
        to
    });
    on_cleanup(stop);
    shown
}

/// Calm, watched, hunted: the class and the word. At the last step they can knock any week.
fn step(l: Lang, p: &Player) -> (&'static str, String) {
    let (class, word) = if p.heat >= p.raid_floor() || crate::law::judge(l, p).is_some() {
        ("hunted", l.of("Hunted", "[Traqué|Traquée|Traqué·e]"))
    } else if p.heat >= WATCHED {
        (
            "watched",
            l.of("Watched", "[Surveillé|Surveillée|Surveillé·e]"),
        )
    } else {
        ("calm", l.of("Calm", "Calme"))
    };
    (class, engine::gendered(word, p.identity.gender))
}

/// Name of the rank, how far to the next one, and what to say about it.
fn rank(l: Lang, p: &Player) -> (String, u32, String) {
    let say = |x: &engine::Text| engine::gendered(l.pick(x), p.identity.gender);
    let cur = p.title();
    match p.next_title() {
        Some(next) => {
            let pct = (p.rep - cur.rep) * 100 / (next.rep - cur.rep).max(1);
            let more = l
                .of(
                    "{n} more rep and you make {rank}. {gift}",
                    "Encore {n} de réputation et tu passes {rank}. {gift}",
                )
                .replace("{n}", &(next.rep - p.rep).to_string())
                .replace("{rank}", &say(&next.name))
                .replace("{gift}", l.pick(&next.reward));
            let more = format!("{}. {more}", crate::powers::level_no(l, p.level()));
            (say(&cur.name), pct, more)
        }
        None => (say(&cur.name), 100, format!("{}.", t(l, Key::TopTitle))),
    }
}

/// What a cell is and how to change it, in a line or two.
fn why(l: Lang, p: &Player, cell: usize) -> String {
    let year = p.life.stage == Stage::LastChapter;
    match cell {
        CASH => l
            .of(
                "What you can spend. Dice and jobs bring it in, and your corners pay every week.",
                "Ce que tu peux dépenser. Les dés et les coups en rapportent, et tes coins paient chaque semaine.",
            )
            .into(),
        RESPECT => format!(
            "{} {}",
            l.of(
                "What the street thinks of you: win fights, keep your word.",
                "Ce que la rue pense de toi : gagne des bagarres, tiens parole.",
            ),
            rank(l, p).2
        ),
        ENERGY => {
            let refill = match (year, p.in_prison()) {
                (true, _) => l.of(
                    "Live the year and it comes back.",
                    "Vis l'année et ça revient.",
                ),
                (_, true) => l.of(
                    "It comes back with every week inside.",
                    "Ça revient à chaque semaine passée dedans.",
                ),
                _ => l.of(
                    "End the week to fill up. You keep 2 at most, in gold.",
                    "Finis la semaine pour recharger. Tu en gardes 2 au plus, en or.",
                ),
            };
            format!(
                "{} {refill}",
                l.of(
                    "Every move costs lightning.",
                    "Chaque action coûte des éclairs."
                )
            )
        }
        HEAT => {
            let judge = crate::law::judge(l, p).map(|j| {
                let mut c = j.chars();
                let first = c.next().map(|c| c.to_uppercase().to_string());
                format!("{}{}. ", first.unwrap_or_default(), c.as_str())
            });
            let text = l
                .of(
                    "How hard the police look at you. At {n} they can knock any week. Lay low to cool it.",
                    "À quel point la police te cherche. À {n}, elle peut débarquer. Fais-toi oublier et ça retombe.",
                )
                .replace("{n}", &p.raid_floor().to_string());
            judge.unwrap_or_default() + &text
        }
        _ if !p.empire.holds.is_empty() => l
            .of(
                "The cities you hold. Win the next one from the map.",
                "Les villes que tu tiens. Gagne la prochaine depuis la carte.",
            )
            .into(),
        _ => l
            .of(
                "Corners you hold: each one pays every week. Take more, and guard them.",
                "Les coins que tu tiens : chacun paie chaque semaine. Prends-en d'autres, et garde-les.",
            )
            .into(),
    }
}

const CROWN: &str = "M1 3l6 5 5-8 5 8 6-5-3 13H4zM4 17.5h16V20H4z";
const SIREN: &str = "M5 17v-4a7 7 0 0 1 14 0v4zM2 19h20v4H2zM11 0h2v4h-2zM2.5 4.5 4 3l3 3-1.5 1.5zM21.5 4.5 20 3l-3 3 1.5 1.5z";
/// The scales instead of the siren: a judge is one card away, or has signed.
const SCALES: &str = "M11 1h2v3l8 1.5v2L13 6v14h5v3H6v-3h5V6L3 7.5v-2L11 4zM4.5 8l4 8.5a4 3 0 0 1-8 0zM19.5 8l4 8.5a4 3 0 0 1-8 0z";
const FLAG: &str = "M2 0h3v24H2zM6 2h13l-4 5 4 5H6z";

fn icon(d: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" aria-hidden="true"><path d=d></path></svg> }
}

#[component]
pub fn ResourceBar(me: RwSignal<Option<PlayerView>>, lang: RwSignal<Lang>) -> impl IntoView {
    let read = move |f: fn(&Player) -> i64| {
        Memo::new(move |_| me.with(|m| m.as_ref().map_or(0, |m| f(&m.player))))
    };
    let cash = counting(read(|p| p.cash));
    let respect = counting(read(|p| p.respect.into()));
    let heat = read(|p| p.heat.into());
    let floor = read(|p| p.raid_floor().into());
    let heat_shown = counting(heat);
    let energy = read(|p| p.hustle.into());
    let most = read(|p| p.hustle_max().into());
    let cities = read(|p| p.empire.holds.len() as i64);
    let ground = read(|p| Tally::of(p).now[GROUND]);
    let judge = Memo::new(move |_| me.with(|m| crate::law::judge(lang.get(), &m.as_ref()?.player)));
    let steps = Memo::new(move |_| me.with(|m| m.as_ref().map(|m| step(lang.get(), &m.player))));
    let rank = Memo::new(move |_| me.with(|m| m.as_ref().map(|m| rank(lang.get(), &m.player))));
    let word = move |k: Key| t(lang.get(), k);

    let strip = Strip {
        root: NodeRef::new(),
        pops: [0; 5].map(|_| RwSignal::new(None)),
        held: StoredValue::new([0; 5]),
        waiting: StoredValue::new(false),
        count: StoredValue::new([0; 5]),
    };
    let tally = Memo::new(move |_| me.with(|m| m.as_ref().map(|m| Tally::of(&m.player))));
    Effect::new(move |was: Option<Option<Tally>>| {
        let now = tally.get();
        if let (Some(now), Some(Some(was))) = (&now, &was) {
            let by = now.since(was);
            if by != [0; 5] {
                strip
                    .held
                    .update_value(|h| h.iter_mut().zip(by).for_each(|(h, b)| *h += b));
                if !strip.waiting.get_value() {
                    strip.waiting.set_value(true);
                    // Once the page has drawn whatever comes with the change.
                    set_timeout(move || strip.show(), Duration::from_millis(80));
                }
            }
        }
        now
    });

    // One explanation at a time; it leaves on its own, or at the next tap.
    let tip = RwSignal::new(None::<(u32, usize)>);
    let asked = StoredValue::new(0u32);
    let ask = move |cell: usize| {
        if tip.get_untracked().is_some_and(|(_, c)| c == cell) {
            return tip.set(None);
        }
        let n = asked.get_value() + 1;
        asked.set_value(n);
        tip.set(Some((n, cell)));
        set_timeout(
            move || {
                if tip
                    .try_get_untracked()
                    .flatten()
                    .is_some_and(|(k, _)| k == n)
                {
                    tip.set(None);
                }
            },
            TIP,
        );
    };
    Effect::new(move |_| {
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            if ev.key() == "Escape" {
                tip.set(None);
            }
        });
        let taps = window_event_listener(leptos::ev::pointerdown, move |ev| {
            #[cfg(feature = "hydrate")]
            {
                use wasm_bindgen::JsCast;
                let on = ev.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
                let root = strip.root.get_untracked();
                if tip.get_untracked().is_some() && !root.is_some_and(|r| r.contains(on.as_ref())) {
                    tip.set(None);
                }
            }
            #[cfg(not(feature = "hydrate"))]
            let _ = ev;
        });
        on_cleanup(move || {
            keys.remove();
            taps.remove();
        });
    });

    // The button lies over its whole cell; the tag of a change lies over its word.
    let extras = move |cell: usize, name: Signal<String>| {
        let pop = strip.pops[cell];
        view! {
            {move || pop.get().map(|Pop { by, .. }| {
                // Pressure is the one that is better lower; spent energy is a price, not a loss.
                let class = match (cell, by > 0) {
                    (ENERGY, false) => "res-pop",
                    (HEAT, false) => "res-pop good",
                    (HEAT, true) => "res-pop bad",
                    (_, true) => "res-pop good",
                    _ => "res-pop bad",
                };
                let much = if cell == CASH { money(lang.get(), by.abs()) } else { by.abs().to_string() };
                let sign = if by > 0 { "+" } else { "\u{2212}" };
                view! { <span class=class aria-hidden="true">{sign}{much}</span> }
            })}
            <button type="button" class="res-why"
                aria-expanded=move || tip.get().is_some_and(|(_, c)| c == cell).to_string()
                aria-label=move || lang.get().of("What is it: {n}", "C'est quoi : {n}").replace("{n}", &name.get())
                on:click=move |_| ask(cell)></button>
        }
    };
    let even = move |cell: usize| strip.pops[cell].get().is_some_and(|p| p.n % 2 == 0);
    let odd = move |cell: usize| strip.pops[cell].get().is_some_and(|p| p.n % 2 == 1);
    let say = move |k: Key| Signal::derive(move || word(k).to_string());

    view! {
        <section class="resbar" node_ref=strip.root aria-label=move || lang.get().of("Where you stand", "Où tu en es")>
            <dl>
                <div class="res res-cash" class:bump=move || even(CASH) class:bump-2=move || odd(CASH)>
                    <dt>{move || word(Key::Cash)}</dt>
                    <dd>
                        <span class="res-num">{move || money(lang.get(), cash.get())}</span>
                        {extras(CASH, say(Key::Cash))}
                    </dd>
                </div>
                <div class="res res-respect" class:bump=move || even(RESPECT) class:bump-2=move || odd(RESPECT)>
                    <dt>{move || word(Key::Respect)}</dt>
                    <dd>
                        <span class="res-num">{icon(CROWN)}{move || respect.get()}</span>
                        {extras(RESPECT, say(Key::Respect))}
                    </dd>
                    <dd class="res-rank" class:top=move || me.with(|m| m.as_ref().is_some_and(|m| m.player.level() + 1 == titles().len()))>
                        <b>{move || rank.get().map(|r| r.0)}</b>
                        <small>{move || rank.get().map(|r| format!("{}\u{202f}%", r.1))}</small>
                        <span class="res-climb" aria-hidden="true">
                            <i style=move || format!("width: {}%", rank.get().map_or(0, |r| r.1))></i>
                        </span>
                    </dd>
                </div>
                <div class="res res-energy" class:empty=move || energy.get() == 0
                    class:over=move || { energy.get() > most.get() }>
                    <dt>{move || word(Key::Hustle)}" "<span>{move || format!("{}/{}", energy.get(), most.get())}</span></dt>
                    <dd style=move || format!("--n: {}", energy.get().max(most.get()))>
                        <span class="volts" aria-hidden="true">
                            {move || {
                                let (e, most) = (energy.get(), most.get());
                                let by = strip.pops[ENERGY].get().map_or(0, |p| p.by);
                                // Cells just spent sit right after the full ones, cells just won right before.
                                (0..e.max(most).max(e - by)).map(|i| view! {
                                    <i class="volt" class:off={i >= e} class:extra={i >= most}
                                        class:spent={i >= e && i < e - by} class:lit={i < e && i >= e - by}
                                        style=format!("--k: {}", if i < e { i - (e - by) } else { i - e })>
                                        {(i >= e && i < e - by).then(|| view! { <b></b><b></b> })}
                                    </i>
                                }).collect_view()
                            }}
                        </span>
                        <span class="res-dry" aria-hidden="true">{move || lang.get().of("Spent", "À sec")}</span>
                        {extras(ENERGY, say(Key::Hustle))}
                    </dd>
                </div>
                <div class="res res-heat" class:bump=move || even(HEAT) class:bump-2=move || odd(HEAT)
                    class:watched=move || steps.get().is_some_and(|s| s.0 == "watched")
                    class:hunted=move || steps.get().is_some_and(|s| s.0 == "hunted")>
                    <dt>{move || word(Key::Heat)}</dt>
                    <dd>
                        <span class="res-num">
                            {move || icon(if judge.get().is_some() { SCALES } else { SIREN })}
                            {move || heat_shown.get()}
                        </span>
                        {extras(HEAT, say(Key::Heat))}
                    </dd>
                    <dd class="res-steps">
                        <b>{move || steps.get().map(|s| s.1)}</b>
                        {move || judge.get().map(|j| view! { <span class="sr-only">", "{j}</span> })}
                        // Each step is as wide as the pressure it covers.
                        <span class="steps" aria-hidden="true" style=move || format!(
                            "grid-template-columns: {}fr {}fr {}fr", WATCHED, floor.get() - i64::from(WATCHED), 100 - floor.get())>
                            {[0, 1, 2].map(|i| view! {
                                <i style=move || {
                                    let marks = [0, i64::from(WATCHED), floor.get(), 100];
                                    let (from, to) = (marks[i], marks[i + 1]);
                                    format!("--fill: {}%", ((heat.get() - from) * 100 / (to - from).max(1)).clamp(0, 100))
                                }></i>
                            })}
                        </span>
                    </dd>
                </div>
                <div class="res res-ground" class:bump=move || even(GROUND) class:bump-2=move || odd(GROUND)>
                    <dt>{move || if cities.get() > 0 { lang.get().of("Cities", "Villes") } else { word(Key::Corners) }}</dt>
                    <dd>
                        <span class="res-num">{icon(FLAG)}{move || ground.get()}</span>
                        {extras(GROUND, Signal::derive(move || if cities.get() > 0 {
                            lang.get().of("Cities", "Villes").to_string()
                        } else {
                            word(Key::Corners).to_string()
                        }))}
                    </dd>
                </div>
            </dl>
            <div role="status" class="res-tips">
                {move || tip.get().and_then(|(_, cell)| {
                    let text = me.with_untracked(|m| m.as_ref().map(|m| why(lang.get(), &m.player, cell)))?;
                    Some(view! { <p class="res-tip" data-cell=cell>{text}</p> })
                })}
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player() -> Player {
        let mut w = engine::starting_world(7).unwrap();
        let city = w.cities[0].id.clone();
        w.join("hud-test-0001", "Sam", "", &city).unwrap();
        w.players[0].clone()
    }

    #[test]
    fn a_change_is_what_moved_and_another_life_is_not_a_change() {
        let was = player();
        let mut p = was.clone();
        (p.cash, p.respect, p.hustle) = (was.cash + 45, was.respect - 2, was.hustle - 1);
        let by = Tally::of(&p).since(&Tally::of(&was));
        assert_eq!(by, [45, -2, -1, 0, 0]);
        p.name = "Somebody else".into();
        assert_eq!(Tally::of(&p).since(&Tally::of(&was)), [0; 5]);
    }

    #[test]
    fn pressure_has_three_steps_and_the_last_is_where_they_knock() {
        let mut p = player();
        for (heat, class) in [
            (0, "calm"),
            (34, "calm"),
            (35, "watched"),
            (74, "watched"),
            (75, "hunted"),
        ] {
            p.heat = heat;
            assert_eq!(step(Lang::Fr, &p).0, class, "at {heat}");
            assert!(!step(Lang::Fr, &p).1.contains('['));
        }
    }

    #[test]
    fn the_climb_runs_from_one_rank_to_the_next_and_stops_at_the_top() {
        let mut p = player();
        for l in [Lang::En, Lang::Fr] {
            for (i, title) in titles().iter().enumerate() {
                p.rep = title.rep;
                let (_, pct, text) = rank(l, &p);
                assert_eq!(pct, if i + 1 == titles().len() { 100 } else { 0 });
                assert!(!text.contains(['{', '[']), "{text}");
            }
            for cell in 0..5 {
                assert!(!why(l, &p, cell).contains(['{', '[']));
            }
        }
    }
}
