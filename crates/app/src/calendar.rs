//! The calendar: the date block in the masthead with its countdown, the full calendar behind it,
//! and the short moment when one week gives way to the next.
//!
//! What it shows comes from `engine::Agenda`, worked out on the server: a question mark here is all
//! the page itself knows. Phone first: five weeks a page, one thumb, nothing to scroll sideways.

use std::time::Duration;

use engine::{
    AHEAD, Agenda, Era, GameDate, Go, Lived, Skip, Stage, Sticker, Sure, TICKS_PER_WEEK, Upcoming,
    date_at, era_at, moon_at,
};
use leptos::prelude::*;

use crate::PlayerView;
use crate::i18n::{self, Lang};
use crate::sound;

type Me = RwSignal<Option<PlayerView>>;

/// "2 weeks" / "2 semaines", or years in the last chapter.
fn span(l: Lang, yearly: bool, n: u64) -> String {
    let unit = match (yearly, n) {
        (false, 1) => l.of("week", "semaine"),
        (false, _) => l.of("weeks", "semaines"),
        (true, 1) => l.of("year", "an"),
        (true, _) => l.of("years", "ans"),
    };
    format!("{n}\u{a0}{unit}")
}

fn in_turns(l: Lang, yearly: bool, n: u64) -> String {
    format!("{} {}", l.of("in", "dans"), span(l, yearly, n))
}

/// The same where every letter counts.
fn in_short(l: Lang, yearly: bool, n: u64) -> String {
    let unit = if yearly {
        l.of("yr", "an")
    } else {
        l.of("wk", "sem.")
    };
    format!("{n}\u{a0}{unit}")
}

/// How red a date is: 0 is plain, 3 is the last week before something bad.
fn alarm(u: &Upcoming) -> u8 {
    match (u.level, u.turns) {
        (3, 0..=1) => 3,
        (3, 2) => 2,
        (3, _) => 1,
        _ => 0,
    }
}

fn season(month: u32) -> &'static str {
    match month {
        12 | 1 | 2 => "winter",
        3..=5 => "spring",
        6..=8 => "summer",
        _ => "autumn",
    }
}

// ── Drawings ──

/// The moon of that night, lit from the right while it grows.
fn moon(tick: u64) -> AnyView {
    let age = f64::from(moon_at(tick)) / 29.53;
    // The edge between light and dark is half an ellipse, bulging one way then the other.
    let edge = (age * std::f64::consts::TAU).cos() * 9.0;
    let (lit, bulge) = if age < 0.5 {
        (1, u8::from(edge < 0.0))
    } else {
        (0, u8::from(edge > 0.0))
    };
    let d = format!(
        "M10 1a9 9 0 0 {lit} 0 18a{:.1} 9 0 0 {bulge} 0-18z",
        edge.abs()
    );
    view! {
        <svg class="cal-moon" viewBox="0 0 20 20" aria-hidden="true">
            <circle cx="10" cy="10" r="9" class="cal-moon-dark"/>
            <path d=d class="cal-moon-lit"/>
        </svg>
    }
    .into_any()
}

/// A sticker, cut out of dark paper. One colour, so it reads at any size.
fn art(what: Sticker) -> AnyView {
    let d = match what {
        // A gavel and its block.
        Sticker::Judge => {
            "M20 6l13 13-4 4-3-3-15 16-5-5 16-15-3-3zM18 4l4-3 16 16-3 4zM24 40h20v5H24zM27 35h14v4H27z"
        }
        // Two men in hats.
        Sticker::Rivals => {
            "M6 13h20v3H6zM10 5h12l1 7H9zM11 17h10v4a5 5 0 0 1-10 0zM3 45V35c0-5 4-7 8-8l5 4 5-4c4 1 8 3 8 8v10zM28 17h17v3H28zM31 10h11l1 6H30zM32 21h9v3a4.5 4.5 0 0 1-9 0zM31 45V33l-2-3 3-1 4 3 4-3c3 1 6 3 6 7v9z"
        }
        // A hat pulled down, and the eyes under it.
        Sticker::Foe => {
            "M14 4h20l3 14H11zM3 19h42v5H3zM11 26h26v7c0 8-6 13-13 13S11 41 11 33zM15 30l7 3-7 2zM33 30l-7 3 7 2zM18 39h12v2H18z"
        }
        // Towers and an arrow coming down on them.
        Sticker::Attack => {
            "M4 24h9v21H4zM15 30h9v15h-9zM26 20h9v25h-9zM37 28h8v17h-8zM20 2h8v9h6L24 22 14 11h6z"
        }
        // Bars, two of them bent apart.
        Sticker::Gate => {
            "M3 4h42v5H3zM3 40h42v5H3zM6 9h4v31H6zM38 9h4v31h-4zM15 9h4c0 6-4 9-4 15s4 10 4 16h-4c0-6-4-10-4-16s4-9 4-15zM29 9h4c0 6 4 9 4 15s-4 10-4 16h-4c0-6 4-10 4-16s-4-9-4-15z"
        }
        // A key.
        Sticker::Home => {
            "M14 6a11 11 0 1 0 8 19l14 14v5h6v-6h4v-6l-19-15A11 11 0 0 0 14 6zM12 12a4 4 0 1 1 0 8 4 4 0 0 1 0-8z"
        }
        // A plaster.
        Sticker::Mend => {
            "M31 4a9 9 0 0 1 13 13L17 44A9 9 0 0 1 4 31zM21 21l3 3 3-3-3-3zM15 27l3 3 3-3-3-3zM27 27l-3 3-3-3 3-3zM27 21l3-3 3 3-3 3z"
        }
        Sticker::Truck => {
            "M2 12h27v22H2zM31 18h8l7 9v7H31zM34 21v6h8l-4-6zM11 33a5 5 0 1 1 0 10 5 5 0 0 1 0-10zM37 33a5 5 0 1 1 0 10 5 5 0 0 1 0-10z"
        }
        // A price tag.
        Sticker::Price => {
            "M4 4h20l21 21-19 19L4 23zM12 9a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM22 20l3-3 11 11-3 3zM17 25l3-3 9 9-3 3z"
        }
        // A sheet torn down the middle.
        Sticker::Pact => {
            "M5 5h17l-4 8 5 7-5 8 4 7-3 9H5zM28 5h15v39H25l3-9-4-7 5-8-5-7zM9 13h6v3H9zM9 21h6v3H9zM33 13h6v3h-6zM33 21h6v3h-6z"
        }
        // Two bats crossed.
        Sticker::War => {
            "M5 4l5-1 17 17-4 4-6-4L4 9zM43 4l-5-1-29 30-4-1-3 4 9 9 4-3-1-4L44 9zM27 28l4-4 7 8 5-1 3 4-9 9-4-3 1-4z"
        }
        Sticker::City => {
            "M4 22h9v23H4zM15 12h11v33H15zM28 27h8v18h-8zM38 18h7v27h-7zM19 2h3v9h-3zM18 17h2v3h-2zM22 17h2v3h-2zM18 24h2v3h-2zM22 24h2v3h-2zM18 31h2v3h-2zM22 31h2v3h-2z"
        }
        // The two plates on a street-corner post.
        Sticker::Corner => {
            "M22 3h4v5h-4zM5 9h34l6 5-6 5H5zM22 20h4v3h-4zM43 24H11l-7 5 7 5h32zM22 35h4v10h-4z"
        }
        // A cake with its candles.
        Sticker::Birthday => {
            "M13 5c3 3 3 6 0 7-3-1-3-4 0-7zM24 2c3 3 3 6 0 7-3-1-3-4 0-7zM35 5c3 3 3 6 0 7-3-1-3-4 0-7zM11 14h4v8h-4zM22 11h4v11h-4zM33 14h4v8h-4zM5 23h38v8c-4 4-7 0-9 0s-5 4-10 0c-5 4-8 0-10 0s-5 4-9 0zM5 35c4 2 7-1 9-1s5 4 10 1c5 3 8-1 10-1s5 3 9 1v10H5z"
        }
        // A page being turned.
        Sticker::Era => {
            "M6 4h36v26L28 45H6zM11 10v5h26v-5zM11 20v3h26v-3zM11 28v3h15v-3zM29 31v9l9-9z"
        }
        // A cap.
        Sticker::GrownUp => {
            "M4 32C4 19 12 11 22 11s17 8 17 18l-1 3zM20 6h5v4h-5zM4 34h33c5 0 8 2 9 5-5 2-12 2-18 1-8-1-16-1-24-1z"
        }
        Sticker::Unknown => {
            "M12 16C12 7 18 3 25 3c8 0 13 5 13 12 0 6-3 9-7 12-3 2-4 4-4 7h-8c0-6 2-9 6-12 3-2 5-4 5-7s-2-5-5-5c-4 0-5 2-6 6zM19 37h8v8h-8z"
        }
        Sticker::Took => "M9 3h5v42H9zM15 5c8-4 13 5 25 0v20c-12 5-17-4-25 0z",
        Sticker::Lost => {
            "M9 3h5v42H9zM15 5c8-4 9 1 13 2l-4 5 5 4-5 4 2 5c-3-1-6-2-11 0zM33 9l8-2v12l-5 2 1-5-5-3z"
        }
        Sticker::Good => {
            "M2 11h44v26H2zM6 15v18h36V15zM24 17a7 7 0 1 1 0 14 7 7 0 0 1 0-14zM9 22h4v4H9zM35 22h4v4h-4z"
        }
        // A blow.
        Sticker::Bad => {
            "M24 1l5 12 12-6-5 13 11 5-12 4 5 13-13-5-4 10-4-11-13 6 6-13-11-5 12-4-6-13 13 6z"
        }
        Sticker::Quiet => "M24 19a5 5 0 1 1 0 10 5 5 0 0 1 0-10z",
    };
    view! {
        <svg class="cal-art" viewBox="0 0 48 48" aria-hidden="true">
            <path d=d fill="currentColor" fill-rule="evenodd"/>
        </svg>
    }
    .into_any()
}

/// What the sky does that month, behind the month's name.
fn sky(month: u32) -> AnyView {
    let d = match season(month) {
        "winter" => {
            "M40 8v24M30 14l20 12M50 14L30 26M96 34v18M88 39l16 8M104 39l-16 8M150 6v28M138 13l24 14M162 13l-24 14M70 62v14M64 66l12 6M76 66l-12 6M184 46v20M175 51l18 10M193 51l-18 10M128 66v12M123 69l10 6M133 69l-10 6"
        }
        "spring" => {
            "M34 4l-8 20M62 22l-10 26M88 2l-9 22M112 28l-10 26M140 6l-9 24M166 26l-9 24M190 4l-9 22M46 56l-7 18M94 60l-7 18M142 58l-7 18M184 58l-7 18"
        }
        "summer" => {
            "M150 40m-19 0a19 19 0 1 0 38 0a19 19 0 1 0-38 0M150 4v11M150 65v11M114 40h11M175 40h11M125 15l8 8M167 57l8 8M175 15l-8 8M133 57l-8 8"
        }
        _ => {
            "M24 36c0-16 12-26 30-28 2 18-8 30-24 30M18 46L42 20M92 58c0-16 12-26 30-28 2 18-8 30-24 30M86 68L110 42M150 34c0-16 12-26 30-28 2 18-8 30-24 30M144 44L168 18"
        }
    };
    view! {
        <svg class="cal-sky" viewBox="0 0 200 80" preserveAspectRatio="xMaxYMid slice" aria-hidden="true">
            <path d=d fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round"/>
        </svg>
    }
    .into_any()
}

// ── In the masthead ──

/// Where the player is, always in sight, and what they are counting down to. Opens the calendar.
#[component]
pub fn DateBlock(me: Me, lang: RwSignal<Lang>, open: RwSignal<bool>) -> impl IntoView {
    move || {
        let l = lang.get();
        me.with(|m| {
            let m = m.as_ref()?;
            let (d, yearly) = (date_at(m.tick), m.agenda.yearly);
            let next = m.agenda.headline().map(|u| {
                let mark = u.sure == Sure::Unknown;
                let name = if mark {
                    l.of("Something's up", "Ça se prépare").to_string()
                } else if u.what == Sticker::Foe {
                    // The first name says it all, and there is no room for more.
                    let name = l.pick(&u.name);
                    name.split_whitespace().next().unwrap_or(name).to_string()
                } else {
                    l.pick(&u.name).to_string()
                };
                (alarm(u), mark, u.what, name, u.turns)
            });
            let date = if yearly {
                d.year.to_string()
            } else {
                i18n::day(l, &d)
            };
            let mut aria = date;
            if let Some((.., name, turns)) = &next {
                aria.push_str(&format!(". {name} {}", in_turns(l, yearly, *turns)));
            }
            aria.push_str(l.of(". Open the calendar", ". Ouvrir le calendrier"));
            let line = match next {
                Some((alarm, mark, what, name, turns)) => {
                    // "The judge in 2 weeks": the paper's own way to say it where there is room.
                    view! {
                        <span class=format!("day-next alarm-{alarm}") class:mark=mark>
                            <i>{art(what)}</i>
                            <b>{name}</b>
                            <span class="day-long">{in_turns(l, yearly, turns)}</span>
                            <span class="day-short">{in_short(l, yearly, turns)}</span>
                        </span>
                    }
                    .into_any()
                }
                None => view! {
                    <span class="day-next calm"><b>{l.of("Nothing planned", "Rien de prévu")}</b></span>
                }
                .into_any(),
            };
            let (big, top) = if yearly {
                let age = l.of("{n} years old", "{n} ans").replace("{n}", &m.player.life.age.to_string());
                (d.year.to_string(), age)
            } else {
                (d.day.to_string(), i18n::month_short(l, d.month, d.year))
            };
            Some(view! {
                <button type="button" class="daybtn" class:yearly=yearly aria-label=aria
                    aria-haspopup="dialog" on:click=move |_| open.set(true)>
                    <span class="day-num" aria-hidden="true"><b>{big}</b></span>
                    <span class="day-side" aria-hidden="true">
                        <span class="day-month">{top}{moon(m.tick)}</span>
                        {line}
                    </span>
                </button>
            })
        })
    }
}

// ── The calendar ──

/// One square of the page: a week, or a year in the last chapter. `at` counts turns from now.
#[derive(Clone, Copy, PartialEq)]
struct Square {
    at: i64,
    tick: u64,
}

/// The squares of a page, `page` months (or handfuls of years) away from the one we are in.
fn squares(now: u64, yearly: bool, page: i64) -> Vec<Square> {
    let week = (now / TICKS_PER_WEEK) as i64;
    let square = |at: i64| {
        let tick = week + if yearly { at * 52 } else { at };
        (tick >= 0).then(|| Square {
            at,
            tick: tick as u64 * TICKS_PER_WEEK,
        })
    };
    if yearly {
        let year = i64::from(date_at(now).year);
        let first = (year - 2005).div_euclid(5) * 5 + 2005 + page * 5;
        return (first..first + 5)
            .filter_map(|y| square(y - year))
            .collect();
    }
    let month = |tick: u64| {
        let d = date_at(tick);
        i64::from(d.year) * 12 + i64::from(d.month)
    };
    let wanted = month(week as u64 * TICKS_PER_WEEK) + page;
    // Five weeks a month at most, from a week that falls in it or next to it.
    let near = page * 4 - 6..=page * 5 + 6;
    near.filter_map(square)
        .filter(|s| month(s.tick) == wanted)
        .collect()
}

/// The page a turn is on.
fn page_of(now: u64, yearly: bool, at: i64) -> i64 {
    (-2..=4)
        .find(|p| squares(now, yearly, *p).iter().any(|s| s.at == at))
        .unwrap_or(0)
}

fn year_of(now: u64, at: i64) -> i64 {
    i64::from(date_at(now).year) + at
}

/// The first and last page with something to read.
fn pages(now: u64, yearly: bool) -> (i64, i64) {
    let week = (now / TICKS_PER_WEEK) as i64;
    let back = if yearly {
        (year_of(now, 0) - 2005).clamp(0, 4)
    } else {
        week.min(4)
    };
    (
        page_of(now, yearly, -back),
        page_of(now, yearly, AHEAD as i64),
    )
}

#[component]
pub fn CalendarSheet(
    me: Me,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    open: RwSignal<bool>,
    /// Takes the player where something can be done about it.
    on_go: Callback<Go>,
) -> impl IntoView {
    let page = RwSignal::new(0i64);
    // The way the last page went: it comes in from that side.
    let turned = RwSignal::new(0i64);
    // The turn being read, counted from now; 0 is the overview.
    let pick = RwSignal::new(0i64);
    let clock = Memo::new(move |_| {
        me.with(|m| m.as_ref().map_or((0, false), |m| (m.tick, m.agenda.yearly)))
    });
    // It always opens on today.
    Effect::new(move |_| {
        if open.get() {
            page.set(0);
            turned.set(0);
            pick.set(0);
        }
    });
    let flip = move |by: i64| {
        let (now, yearly) = clock.get_untracked();
        let (first, last) = pages(now, yearly);
        let to = (page.get_untracked() + by).clamp(first, last);
        if to != page.get_untracked() {
            turned.set(by);
            page.set(to);
            sound::fx::cue("tick");
        }
    };
    let read = Callback::new(move |at: i64| {
        let (now, yearly) = clock.get_untracked();
        if at.unsigned_abs() <= AHEAD {
            flip(page_of(now, yearly, at) - page.get_untracked());
        }
        pick.set(at);
    });
    let close = move |_| open.set(false);
    move || {
        open.get().then(|| {
            let edge = move |by: i64| {
                let (now, yearly) = clock.get();
                let (first, last) = pages(now, yearly);
                if by < 0 { page.get() <= first } else { page.get() >= last }
            };
            // The month the arrow leads to.
            let name = move |by: i64| {
                let (now, yearly) = clock.get();
                let to = squares(now, yearly, page.get() + by).first().copied();
                to.filter(|_| !edge(by) && !yearly).map(|s| {
                    let d = date_at(s.tick);
                    // Short, so the longest month fits a thumb-wide button.
                    let short = i18n::month_short(lang.get(), d.month, d.year);
                    let end = short.find(' ').unwrap_or(short.len());
                    short[..end].to_string()
                })
            };
            view! {
                <div class="cal-wash" on:click=close></div>
                <section class="calsheet" role="dialog" aria-modal="true"
                    aria-label=move || lang.get().of("Calendar", "Calendrier")
                    on:keydown=move |ev| match ev.key().as_str() {
                        "ArrowLeft" => flip(-1),
                        "ArrowRight" => flip(1),
                        _ => {}
                    }>
                    <div class="cal-scroll">
                        {move || {
                            let (now, yearly) = clock.get();
                            let p = page.get();
                            view! { <Month me lang pick read now yearly page=p from=turned.get_untracked()/> }
                        }}
                        <div class="cal-under">
                            <Reading me lang fill pick read on_go open/>
                            <LifeLine me lang/>
                        </div>
                    </div>
                    <nav class="cal-foot">
                        <button type="button" class="cal-turn" disabled=move || edge(-1) on:click=move |_| flip(-1)
                            aria-label=move || lang.get().of("Page before", "Page précédente")>"◀ "{move || name(-1)}</button>
                        <button type="button" class="cal-close" on:click=close>
                            {move || lang.get().of("Close", "Fermer")}
                        </button>
                        <button type="button" class="cal-turn" disabled=move || edge(1) on:click=move |_| flip(1)
                            aria-label=move || lang.get().of("Next page", "Page suivante")>{move || name(1)}" ▶"</button>
                    </nav>
                </section>
            }
        })
    }
}

/// A month as a chapter: its name, its sky, and its weeks going up like stairs.
#[component]
fn Month(
    me: Me,
    lang: RwSignal<Lang>,
    pick: RwSignal<i64>,
    read: Callback<i64>,
    now: u64,
    yearly: bool,
    page: i64,
    /// The side it comes in from: -1, 1, or 0 when the calendar just opened.
    from: i64,
) -> impl IntoView {
    let weeks = squares(now, yearly, page);
    let (first, count) = (weeks.first().copied(), weeks.len());
    let head = move || {
        let l = lang.get();
        let tick = first.map_or(now, |s| s.tick);
        let d = date_at(tick);
        let (name, small) = if yearly {
            let from = year_of(now, first.map_or(0, |s| s.at));
            (
                l.of("The last chapter", "Le dernier chapitre").to_string(),
                format!("{from}-{}", from + 4),
            )
        } else {
            (i18n::month_name(l, d.month), d.year.to_string())
        };
        let month = if yearly { 10 } else { d.month };
        view! {
            <header class=format!("cal-head {}", season(month)) class:yearly=yearly>
                {sky(month)}
                <h2><span>{name}</span><small>{small}</small></h2>
            </header>
        }
    };
    let tiles = move || {
        let l = lang.get();
        me.with(|m| {
            let a = m.as_ref().map(|m| m.agenda.clone()).unwrap_or_default();
            weeks
                .iter()
                .enumerate()
                .map(|(i, s)| tile(l, &a, i, *s, now, pick, read))
                .collect_view()
        })
    };
    let side = match from {
        0 => "cal-month",
        1.. => "cal-month from-right",
        _ => "cal-month from-left",
    };
    view! {
        <div class=side>
            {head}
            <div class="cal-strip" style=format!("--count: {count}")>{tiles}</div>
        </div>
    }
}

fn tile(
    l: Lang,
    a: &Agenda,
    i: usize,
    s: Square,
    now: u64,
    pick: RwSignal<i64>,
    read: Callback<i64>,
) -> impl IntoView + use<> {
    let at = s.at;
    let d = date_at(s.tick);
    let ahead: Vec<&Upcoming> = (a.next.iter()).filter(|u| u.turns as i64 == at).collect();
    let lived = a.past.iter().find(|p| p.ago as i64 == -at);
    let known: Vec<&&Upcoming> = ahead.iter().filter(|u| u.sure != Sure::Unknown).collect();
    let mark = ahead.len() > known.len();
    // The loudest sticker, and how many are under it.
    let top = (known.iter().max_by_key(|u| u.level))
        .map(|u| u.what)
        .or(mark.then_some(Sticker::Unknown));
    let under = ahead.len().saturating_sub(1);
    let red = ahead.iter().map(|u| alarm(u)).max().unwrap_or(0);
    let when = match at {
        0 => "now",
        1.. => "ahead",
        _ => "past",
    };
    let (num, date) = if a.yearly {
        let y = year_of(now, at);
        (format!("{:02}", y % 100), y.to_string())
    } else {
        (d.day.to_string(), i18n::day(l, &d))
    };
    let mut aria = date;
    let mut say = |t: &str| aria.push_str(&format!(". {t}"));
    match at {
        0 => say(l.of("You are here", "Tu es ici")),
        1.. => ahead.iter().for_each(|u| say(l.pick(&u.name))),
        _ => say(l.of("Behind you", "Derrière toi")),
    }
    let sticker = match (at, lived, top) {
        (0, ..) => view! {
            <span class="wk-here" aria-hidden="true">{l.of("Now", "Ici")}</span>
        }
        .into_any(),
        (_, Some(p), _) => view! {
            <span class="wk-art" class:good={p.tone == engine::Tone::Good}
                class:bad={p.tone == engine::Tone::Bad}>{art(p.what)}</span>
        }
        .into_any(),
        (_, _, Some(what)) => view! {
            <span class="wk-art" class:mark={what == Sticker::Unknown}>
                {art(what)}
                {(under > 0).then(|| view! { <em>{format!("+{under}")}</em> })}
            </span>
        }
        .into_any(),
        _ => ().into_any(),
    };
    let cross = (at < 0).then(|| {
        view! {
            <svg class="wk-cross" viewBox="0 0 60 100" preserveAspectRatio="none" aria-hidden="true">
                <path d="M6 14C20 34 38 62 56 88l-5 4C34 70 16 42 3 18z M54 10C42 36 22 66 7 92l-5-3C16 62 36 34 49 8z" fill="currentColor"/>
            </svg>
        }
    });
    view! {
        <button type="button" class=format!("wk {when} alarm-{red}") class:on=move || pick.get() == at
            style=format!("--i: {i}") aria-label=aria aria-pressed=move || (pick.get() == at).to_string()
            aria-current=(at == 0).then_some("date")
            on:click=move |_| read.run(at)>
            <b class="wk-num" aria-hidden="true">{num}</b>
            {sticker}
            {cross}
        </button>
    }
}

/// "Week of June 19": the page above already says the year.
fn week_of(l: Lang, d: &GameDate) -> String {
    let day = i18n::day(l, d);
    let day = day.trim_end_matches(&d.year.to_string());
    let day = match (l, d.day) {
        (Lang::Fr, 1) => day.replacen('1', "1er", 1),
        _ => day.to_string(),
    };
    l.of("Week of {d}", "Semaine du {d}")
        .replace("{d}", day.trim_end_matches([',', ' ']))
}

/// Under the strip: what is coming, or the one turn the player tapped.
#[component]
fn Reading(
    me: Me,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    pick: RwSignal<i64>,
    read: Callback<i64>,
    on_go: Callback<Go>,
    open: RwSignal<bool>,
) -> impl IntoView {
    move || {
        let l = lang.get();
        let at = pick.get();
        me.with(|m| {
            let m = m.as_ref()?;
            let a = &m.agenda;
            let yearly = a.yearly;
            if at == 0 {
                return Some(overview(l, m, fill, read));
            }
            let title = if yearly {
                year_of(m.tick, at).to_string()
            } else if at < 0 {
                let d = date_at(m.tick.saturating_sub(at.unsigned_abs() * TICKS_PER_WEEK));
                week_of(l, &d)
            } else {
                let d = date_at((m.tick / TICKS_PER_WEEK + at as u64) * TICKS_PER_WEEK);
                week_of(l, &d)
            };
            let ago = if at > 0 {
                in_turns(l, yearly, at as u64)
            } else {
                l.of("{n} ago", "il y a {n}")
                    .replace("{n}", &span(l, yearly, at.unsigned_abs()))
            };
            let body = if at < 0 {
                past(l, a.past.iter().find(|p| p.ago as i64 == -at), fill).into_any()
            } else {
                let all: Vec<_> = (a.next.iter())
                    .filter(|u| u.turns as i64 == at)
                    .map(|u| entry(l, u, fill, on_go, open))
                    .collect();
                if all.is_empty() {
                    let pay = m.player.weekly_net();
                    let line = if at as u64 > AHEAD {
                        l.of("Too far to say.", "Trop loin pour le dire.")
                            .to_string()
                    } else if pay > 0 && !yearly && !m.player.in_prison() {
                        l.of(
                            "Nothing planned. Your corners bring in about {n}.",
                            "Rien de prévu. Tes coins rapportent environ {n}.",
                        )
                        .replace("{n}", &i18n::money(l, pay))
                    } else {
                        l.of(
                            "Nothing planned. That can change.",
                            "Rien de prévu. Ça peut changer.",
                        )
                        .to_string()
                    };
                    view! { <p class="cal-none">{line}</p> }.into_any()
                } else {
                    all.collect_view().into_any()
                }
            };
            Some(
                view! {
                    <div class="cal-read">
                        <h3><span>{title}</span><small>{ago}</small></h3>
                        {body}
                        <button type="button" class="cal-back" on:click=move |_| read.run(0)>
                            {l.of("Back to today", "Revenir à aujourd'hui")}
                        </button>
                    </div>
                }
                .into_any(),
            )
        })
    }
}

/// Today, and the dates that matter, soonest first. A tap opens one.
fn overview(
    l: Lang,
    m: &PlayerView,
    fill: Callback<String, String>,
    read: Callback<i64>,
) -> AnyView {
    let yearly = m.agenda.yearly;
    let rows = (m.agenda.next.iter())
        .map(|u| {
            let at = u.turns as i64;
            let unknown = u.sure == Sure::Unknown;
            view! {
                <li>
                    <button type="button" class=format!("cal-row alarm-{}", alarm(u)) class:mark=unknown
                        on:click=move |_| read.run(at)>
                        <i>{art(u.what)}</i>
                        <b>{fill.run(l.pick(&u.name).to_string())}</b>
                        <span>{in_turns(l, yearly, u.turns)}</span>
                    </button>
                </li>
            }
        })
        .collect_view();
    view! {
        <div class="cal-read">
            <h3><span>{l.of("What's coming", "Ce qui arrive")}</span></h3>
            <ul class="cal-list">{rows}</ul>
        </div>
    }
    .into_any()
}

fn entry(
    l: Lang,
    u: &Upcoming,
    fill: Callback<String, String>,
    on_go: Callback<Go>,
    open: RwSignal<bool>,
) -> impl IntoView + use<> {
    let sure = match u.sure {
        Sure::Known => None,
        Sure::Rumour => Some(l.of("Not certain", "Pas sûr")),
        Sure::Unknown => None,
    };
    let go = u.go.clone();
    let label = match &go {
        Go::Nowhere => None,
        Go::City(_) => Some(l.of("See the city", "Voir la ville")),
        Go::Street => Some(l.of("Go down to the street", "Descendre dans la rue")),
        Go::Corner(_) => Some(l.of("See the corners", "Voir les coins")),
        Go::Crew => Some(l.of("See the crew", "Voir l'équipe")),
    };
    view! {
        <article class=format!("cal-entry alarm-{}", alarm(u)) class:mark={u.sure == Sure::Unknown}>
            <i>{art(u.what)}</i>
            <div>
                <h4>{fill.run(l.pick(&u.name).to_string())}{sure.map(|s| view! { <em>{s}</em> })}</h4>
                <p>{fill.run(l.pick(&u.line).to_string())}</p>
                {label.map(|label| view! {
                    <button type="button" class="cal-go" on:click=move |_| {
                        open.set(false);
                        on_go.run(go.clone());
                    }>{label}</button>
                })}
            </div>
        </article>
    }
}

fn past(l: Lang, p: Option<&Lived>, fill: Callback<String, String>) -> impl IntoView + use<> {
    let Some(p) = p else {
        return view! {
            <p class="cal-none">{l.of("Nobody wrote that week down.", "Personne n'a noté cette semaine-là.")}</p>
        }
        .into_any();
    };
    let line = p.line.as_ref().map_or_else(
        || l.of("A quiet one.", "Une semaine calme.").to_string(),
        |t| fill.run(l.pick(t).to_string()),
    );
    view! {
        <article class="cal-entry lived">
            <i>{art(p.what)}</i>
            <div>
                <p>{line}</p>
                <p class="cal-cash">{l.of("In your pocket: ", "Dans ta poche : ")}<b>{i18n::gain(l, p.cash)}</b></p>
            </div>
        </article>
    }
    .into_any()
}

// ── The whole life ──

const ERAS: [(i32, i32, Era); 6] = [
    (1980, 1983, Era::Vacuum),
    (1983, 1986, Era::WhiteWave),
    (1986, 1990, Era::Crackdown),
    (1990, 1995, Era::Wars),
    (1995, 2000, Era::Reckoning),
    (2000, 2005, Era::Millennium),
];
/// The room old age gets on the line, in years.
const LAST: f64 = 6.0;

/// 1980 to the end, on one line, with the player on it.
#[component]
fn LifeLine(me: Me, lang: RwSignal<Lang>) -> impl IntoView {
    let picked = RwSignal::new(None::<usize>);
    move || {
        let l = lang.get();
        me.with(|m| {
            let m = m.as_ref()?;
            let (life, d) = (&m.player.life, date_at(m.tick));
            let old = life.stage == Stage::LastChapter || d.year >= 2005;
            let here = if old {
                ERAS.len()
            } else {
                (ERAS.iter()).position(|(_, _, e)| *e == era_at(m.tick)).unwrap_or(0)
            };
            // How far into a stretch a date is, in percent. The last one has no end anybody knows:
            // the marker slows down there and never reaches the edge.
            let year = f64::from(d.year) + f64::from(d.month - 1) / 12.0;
            let along = match ERAS.get(here) {
                Some((a, b, _)) => (year - f64::from(*a)) / f64::from(b - a),
                None => (year - 2005.0) / (year - 2005.0 + 14.0),
            };
            let shown = picked.get().unwrap_or(here);
            let name = |i: usize| match ERAS.get(i) {
                Some((.., e)) => i18n::era(l, *e),
                None => l.of("The last chapter", "Le dernier chapitre"),
            };
            let years_of = |i: usize| match ERAS.get(i) {
                Some((a, b, _)) => format!("{a}-{}", b - 1),
                None => l.of("2005 to the end", "2005 jusqu'à la fin").to_string(),
            };
            let parts = (0..=ERAS.len())
                .map(|i| {
                    let wide = ERAS.get(i).map_or(LAST, |(a, b, _)| f64::from(b - a));
                    let (from, to) = ERAS.get(i).map_or((2005, 2100), |(a, b, _)| (*a, *b));
                    // A handover happened there: the name went to somebody else.
                    let graves = (life.lineage.iter())
                        .filter(|f| (from..to).contains(&f.to))
                        .map(|f| {
                            let x = 100.0 * f64::from(f.to - from) / wide;
                            view! { <i class="line-grave" aria-hidden="true" style=format!("left: {x:.0}%")>"†"</i> }
                        })
                        .collect_view();
                    let you = (i == here).then(|| view! {
                        <i class="line-you" aria-hidden="true" style=format!("left: {:.1}%", 100.0 * along)></i>
                    });
                    let state = match i.cmp(&here) {
                        std::cmp::Ordering::Less => "gone",
                        std::cmp::Ordering::Equal => "here",
                        std::cmp::Ordering::Greater => "later",
                    };
                    view! {
                        <button type="button" class=format!("line-era {state}") class:on={i == shown}
                            class:end={i == ERAS.len()} style=format!("flex-grow: {wide}")
                            aria-label=format!("{}, {}", name(i), years_of(i))
                            on:click=move |_| picked.set(Some(i))>
                            <span aria-hidden="true">{format!("{:02}", from % 100)}</span>
                            <b aria-hidden="true">{name(i)}</b>
                            {graves}
                            {you}
                        </button>
                    }
                })
                .collect_view();
            let g = |t: String| engine::gendered(&t, m.player.identity.gender);
            let age = l.of("{n} years old", "{n} ans").replace("{n}", &life.age.to_string());
            let stage = g(l.pick(&engine::stage_name(life.stage)).to_string());
            Some(view! {
                <section class="lifeline" aria-label=l.of("Your whole life", "Toute ta vie")>
                    <h3><span>{age}</span><small>{stage}</small></h3>
                    <div class="line-track">
                        {parts}
                    </div>
                    <p class="line-name" aria-live="polite"><b>{name(shown)}</b>" "{years_of(shown)}</p>
                </section>
            })
        })
    }
}

// ── The week gives way to the next ──

/// Turns that just went by, and what to do once they have been shown.
#[derive(Clone)]
pub struct Passing {
    from: u64,
    to: u64,
    /// Several weeks in one go, with their running totals.
    skip: Option<Skip>,
    /// What was marked on that very week, and came.
    today: Option<(Sticker, engine::Text)>,
    pub then: Callback<()>,
}

impl Passing {
    /// What there is to show between two views of the player. Nothing when time stood still, or
    /// when the turn brings a page of its own: two of them in a row would only be in the way.
    pub fn between(
        was: &PlayerView,
        now: &PlayerView,
        skip: Option<Skip>,
        then: Callback<()>,
    ) -> Option<Passing> {
        if now.tick <= was.tick || (skip.is_none() && loud(was, now)) {
            return None;
        }
        let turns = skip.as_ref().map_or(1, |s| u64::from(s.turns));
        let today = (was.agenda.next.iter())
            .filter(|u| u.turns == turns && u.sure == Sure::Known && u.level > 0 && came(u, now))
            .max_by_key(|u| u.level)
            .map(|u| (u.what, u.name.clone()));
        Some(Passing {
            from: was.tick,
            to: now.tick,
            skip,
            today,
            then,
        })
    }
}

/// A full page follows by itself: the year in the paper, an ending, an heir, a celebration.
fn loud(was: &PlayerView, now: &PlayerView) -> bool {
    let last = |v: &PlayerView| v.player.life.years.last().map(|y| y.tick);
    last(was) != last(now)
        || now.ending.is_some()
        || was.player.life.succession != now.player.life.succession
        || was.player.event_seq != now.player.event_seq
}

/// A date on the page is a plan; this says whether it held.
fn came(u: &Upcoming, now: &PlayerView) -> bool {
    let p = &now.player;
    match u.what {
        Sticker::Judge | Sticker::Rivals => p.threat_at_door(),
        Sticker::Foe => (now.situation.as_ref()).is_some_and(|s| s.id.starts_with("foe_")),
        Sticker::Gate => !p.in_prison(),
        Sticker::Corner => p.settling == 0,
        Sticker::Truck => p.runs.road.is_none(),
        Sticker::War => p.empire.war.is_none(),
        _ => true,
    }
}

/// The band slams in, then the marker lands (one week) or runs (several), then it is held.
const SLAM: u64 = 240;
const HOLD: u64 = 480;
/// One week, all in: a sticker needs a little longer to be read.
const ONE: u64 = 1_000;
const ONE_WITH: u64 = 1_250;

/// How long the marker stays on each week when it runs over several.
fn step(weeks: usize) -> u64 {
    (900 / weeks.max(1) as u64).clamp(38, 170)
}

/// The strip across the screen: the last week is crossed out and the new one stamped in red. A tap
/// or a key ends it at once.
#[component]
pub fn WeekChange(passing: RwSignal<Option<Passing>>, lang: RwSignal<Lang>) -> impl IntoView {
    let end = move || {
        if let Some(p) = passing.try_update(Option::take).flatten() {
            p.then.run(());
        }
    };
    move || {
        let p = passing.get()?;
        let l = lang.get_untracked();
        let n = p.skip.as_ref().map_or(1, |s| s.weeks.len().max(1));
        let one = n == 1;
        let step = step(n);
        let life = match (one, &p.today) {
            (true, None) => ONE,
            (true, Some(_)) => ONE_WITH,
            _ => SLAM + step * n as u64 + HOLD,
        };
        let mut timers = vec![set_timeout_with_handle(end, Duration::from_millis(life)).ok()];
        sound::fx::cue("day");
        // The marker reaches the first week at once when it is stamped, one step later when it runs.
        let lands = move |i: u64| SLAM + step * if one { 0 } else { i };
        for i in 1..=n as u64 {
            let at = Duration::from_millis(lands(i));
            timers.push(set_timeout_with_handle(|| sound::fx::cue("tick"), at).ok());
        }
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            ev.prevent_default();
            end();
        });
        on_cleanup(move || {
            timers.into_iter().flatten().for_each(|t| t.clear());
            keys.remove();
        });
        // A square per week, with two behind and two ahead of a single one.
        let (behind, ahead) = if one { (1, 2) } else { (0, 1) };
        let week = |at: i64| {
            let start = (p.to / TICKS_PER_WEEK) as i64 - (n as i64 - at);
            (start >= 0).then(|| start as u64 * TICKS_PER_WEEK)
        };
        let number = |tick: u64| date_at(tick).day.to_string();
        let cells = (-behind..=n as i64 + ahead)
            .map(|at| {
                let state = match at {
                    a if a < 0 => "past",
                    a if a < n as i64 => "passed",
                    a if a == n as i64 => "new",
                    _ => "ahead",
                };
                let delay = lands(at.max(0) as u64 + 1);
                view! {
                    <span class=format!("wkc-cell {state}") style=format!("--at: {delay}ms")>
                        {week(at).map(number)}
                    </span>
                }
            })
            .collect_view();
        // Nine squares fit; a longer stretch slides under the marker.
        let total = n + 1 + (behind + ahead) as usize;
        let shown = total.min(9);
        let faces = (0..=n)
            .map(|i| {
                // One frame a week; the page underneath the last one is the week we land on.
                let tick = week(i as i64).unwrap_or(p.from);
                let on = if i == 0 { 0 } else { lands(i as u64) };
                let off = lands(i as u64 + 1);
                let d = date_at(tick);
                let sum = (i > 0).then(|| p.skip.as_ref()?.weeks.get(i - 1).copied()).flatten();
                let class = if i == n { "wkc-face last" } else { "wkc-face" };
                view! {
                    <span class=class style=format!("--on: {on}ms; --off: {off}ms")>
                        <small>{i18n::month_year(l, d.month, d.year)}</small>
                        <b>{number(tick)}</b>
                        {sum.map(|w| view! {
                            <em><span>{i18n::gain(l, w.cash)}</span><span>"▲ "{i18n::signed(w.heat)}</span></em>
                        })}
                    </span>
                }
            })
            .collect_view();
        let today = p.today.map(|(what, name)| {
            view! {
                <span class="wkc-today">
                    <i>{art(what)}</i>
                    <span><small>{l.of("Today", "Aujourd'hui")}</small><b>{l.pick(&name).to_string()}</b></span>
                </span>
            }
        });
        let style = format!(
            "--life: {life}ms; --slam: {SLAM}ms; --run: {}ms; --n: {n}; --shown: {shown}; --total: {total}; --from: {behind}",
            step * n as u64
        );
        Some(view! {
            <button type="button" class="weeks-by" class:one=one style=style
                aria-label=l.of("Go on", "Continuer") on:click=move |_| end()>
                <span class="wkc-band" aria-hidden="true">
                    <span class="wkc-row">
                        {cells}
                        <i class="wkc-old"></i>
                        <i class="wkc-ring"></i>
                    </span>
                </span>
                <span class="wkc-big" aria-hidden="true">{faces}</span>
                {today}
            </button>
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEEK: u64 = TICKS_PER_WEEK;

    #[test]
    fn a_month_has_its_own_weeks_and_no_other() {
        // January 1980 starts on day one; five weeks begin in it.
        let days: Vec<u32> = squares(0, false, 0)
            .iter()
            .map(|s| date_at(s.tick).day)
            .collect();
        assert_eq!(days, [1, 8, 15, 22, 29]);
        assert!(
            squares(0, false, -1).is_empty(),
            "nothing before the first day"
        );
        // Every week of twenty-four years is on exactly one page, whatever the page is counted from.
        for now in 0..1_300u64 {
            for at in -4..=AHEAD as i64 {
                let on = (-2..=4)
                    .filter(|p| squares(now * WEEK, false, *p).iter().any(|s| s.at == at))
                    .count();
                assert_eq!(on, usize::from(now as i64 + at >= 0), "week {now}, {at}");
            }
            assert!(squares(now * WEEK, false, 0).len() <= 5);
        }
    }

    #[test]
    fn old_age_turns_five_years_at_a_time() {
        let now = 27 * 52 * WEEK + 8 * WEEK;
        let year = date_at(now).year;
        assert_eq!(year, 2007);
        let years: Vec<i64> = squares(now, true, 0)
            .iter()
            .map(|s| year_of(now, s.at))
            .collect();
        assert_eq!(years, [2005, 2006, 2007, 2008, 2009]);
        assert_eq!(pages(now, true), (0, 2));
    }

    #[test]
    fn a_long_stretch_never_keeps_the_player() {
        for n in 2..=26 {
            assert!(SLAM + step(n) * n as u64 + HOLD <= 1_750, "{n} weeks");
        }
    }
}
