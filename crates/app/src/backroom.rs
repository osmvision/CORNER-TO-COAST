//! The Back Room on the page: one drawing that fills up as the gang spends, and what to buy next.
//!
//! The drawing is made of the pieces in backroom.svg, stacked from the wall to the front. What is
//! still to come hangs in the air as a dashed outline with its price.

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::OnceLock;

use engine::{Player, Thing, things};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::i18n::{Lang, error, money};
use crate::sound::fx;
use crate::{PlayerView, buy_thing, cast};

/// Steps past the next one that are already drawn in outline.
const AHEAD: u8 = 2;
/// The drawing is this wide and this high.
const SIZE: (f64, f64) = (1000.0, 860.0);

/// Where a thing stands: its tap area, its outline before it comes, and where its price hangs.
struct Place {
    id: &'static str,
    spot: [f64; 4],
    outline: &'static str,
    tag: (i32, i32),
}

const fn at(id: &'static str, spot: [f64; 4], outline: &'static str, tag: (i32, i32)) -> Place {
    Place {
        id,
        spot,
        outline,
        tag,
    }
}

/// From the back of the room to the front: a tap takes the one nearest to the player.
const PLACES: [Place; 16] = [
    at(
        "floor",
        [250.0, 560.0, 380.0, 120.0],
        "M300 566H590L632 676H250Z",
        (441, 622),
    ),
    at(
        "club",
        [272.0, 236.0, 370.0, 146.0],
        "M272 480V300Q272 236 336 236H578Q642 236 642 300V480",
        (457, 320),
    ),
    at(
        "neon",
        [248.0, 110.0, 400.0, 118.0],
        "M264 124H632Q650 124 650 142V210Q650 228 632 228H264Q246 228 246 210V142Q246 124 264 124Z",
        (580, 236),
    ),
    at(
        "deed",
        [714.0, 108.0, 126.0, 84.0],
        "M718 112H836V188H718Z",
        (777, 150),
    ),
    at(
        "door",
        [10.0, 170.0, 116.0, 340.0],
        "M22 157L114 175V519L22 555Z",
        (74, 340),
    ),
    at(
        "phone",
        [156.0, 164.0, 90.0, 130.0],
        "M160 186Q162 168 200 164T240 186V204H232V292H168V204H160Z",
        (200, 240),
    ),
    at(
        "jukebox",
        [162.0, 306.0, 114.0, 210.0],
        "M168 510V370Q168 312 226 312T284 370V510Z",
        (226, 430),
    ),
    at(
        "couch",
        [276.0, 380.0, 338.0, 160.0],
        "M276 436Q276 416 300 416Q302 384 330 382H556Q586 384 588 416Q612 416 612 436V536H276Z",
        (444, 470),
    ),
    at(
        "bag",
        [630.0, 200.0, 86.0, 220.0],
        "M672 92V200M638 226Q672 212 706 226L710 398Q672 420 634 398Z",
        (672, 312),
    ),
    at(
        "safe",
        [728.0, 384.0, 132.0, 124.0],
        "M730 392L746 376H858V488L842 504H730Z",
        (794, 446),
    ),
    at(
        "radio",
        [732.0, 312.0, 130.0, 70.0],
        "M738 326L748 317H856V370L846 380H738ZM838 317L866 222",
        (797, 350),
    ),
    at(
        "cards",
        [540.0, 520.0, 250.0, 210.0],
        "M540 606Q544 566 664 564T788 606Q786 640 700 652L694 740H610L620 654Q542 642 540 606Z",
        (664, 612),
    ),
    at(
        "desk",
        [250.0, 610.0, 314.0, 222.0],
        "M250 698L292 668H524L564 698V716H552V832H262V716H250Z",
        (407, 772),
    ),
    at("bed", [250.0, 596.0, 440.0, 240.0], "", (407, 772)),
    at(
        "bar",
        [800.0, 540.0, 200.0, 292.0],
        "M1000 548H846L800 596V622H814V832H1000M876 200L992 176V446L876 420Z",
        (894, 700),
    ),
    at(
        "bench",
        [8.0, 540.0, 254.0, 246.0],
        "M10 616L40 588H262V618L244 644H226V784H30V644H10Z",
        (134, 660),
    ),
];

fn place(id: &str) -> Option<&'static Place> {
    PLACES.iter().find(|p| p.id == id)
}

/// One piece of the drawing.
fn piece(id: &str) -> &'static str {
    static PIECES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    PIECES
        .get_or_init(|| {
            (include_str!("backroom.svg").lines())
                .filter_map(|l| l.strip_prefix("<!--")?.split_once("-->"))
                .collect()
        })
        .get(id)
        .copied()
        .unwrap_or_default()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The gang's name on the wall, in paint or in neon. A long one takes two lines.
fn name_on_wall(name: &str, color: &str, neon: bool) -> String {
    let long = name.chars().count() > 12;
    let middle = name.len() / 2;
    let cut = (name.match_indices(' ').map(|(i, _)| i))
        .filter(|_| long)
        .min_by_key(|i| i.abs_diff(middle));
    let lines: Vec<&str> = match cut {
        Some(i) => vec![&name[..i], &name[i + 1..]],
        None => vec![name],
    };
    let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1);
    let most = match (lines.len(), neon) {
        (1, false) => 92,
        (1, true) => 74,
        (_, false) => 58,
        (_, true) => 42,
    };
    let size = most.min(660 / widest.max(1));
    let middle = if neon { 176 } else { 182 };
    let first = middle + size * 35 / 100 - (lines.len() - 1) * size / 2;
    let spans: String = (lines.iter().enumerate())
        .map(|(i, l)| {
            format!(
                r#"<tspan x="447" y="{}">{}</tspan>"#,
                first + i * size,
                escape(l)
            )
        })
        .collect();
    if neon {
        // Black paint would make a dead tube.
        let glow = if color == "#23211e" { "#e8e2d0" } else { color };
        format!(
            r#"<g class="room-neon" style="--glow:{glow}">{}<text font-size="{size}">{spans}</text></g>"#,
            piece("neon-frame")
        )
    } else {
        format!(
            r#"<text class="room-paint" fill="{color}" font-size="{size}" transform="rotate(-3 447 182)">{spans}</text>"#
        )
    }
}

const DEFS: &str = concat!(
    r##"<defs><pattern id="br-hatch" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><path d="M0 0V9" stroke="#121110" stroke-width="3" opacity=".5"/></pattern>"##,
    r##"<pattern id="br-dots" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(30)"><circle cx="4.5" cy="4.5" r="2" fill="#121110" opacity=".45"/></pattern>"##,
    r##"<radialGradient id="br-dim" cx=".5" cy=".17" r=".85"><stop offset="0" stop-color="#ffefb0" stop-opacity=".3"/><stop offset=".22" stop-color="#ffe6a0" stop-opacity=".1"/><stop offset=".5" stop-color="#121110" stop-opacity=".28"/><stop offset="1" stop-color="#0c0a08" stop-opacity=".8"/></radialGradient>"##,
    r##"<radialGradient id="br-room" cx=".5" cy=".35" r=".85"><stop offset="0" stop-color="#ffe6a0" stop-opacity=".16"/><stop offset=".5" stop-color="#3a1c10" stop-opacity=".1"/><stop offset="1" stop-color="#0c0a08" stop-opacity=".58"/></radialGradient>"##,
    r##"<radialGradient id="br-warm"><stop offset="0" stop-color="#ffd27a" stop-opacity=".9"/><stop offset="1" stop-color="#ffd27a" stop-opacity="0"/></radialGradient>"##,
    r##"<radialGradient id="br-glow" cx=".5" cy="1" r=".9"><stop offset="0" stop-color="#ff7a4d" stop-opacity=".85"/><stop offset="1" stop-color="#7d1535" stop-opacity="0"/></radialGradient></defs>"##,
);

/// The whole drawing. `fresh` has just been carried in; `lit` is the thing the player touched.
fn drawing(p: &Player, lang: Lang, fresh: Option<&str>, lit: Option<&str>) -> String {
    let has = |id: &str| p.owns(id);
    let one = |id: &str| {
        let new = if fresh == Some(id) { " fresh" } else { "" };
        let on = if lit == Some(id) { " lit" } else { "" };
        format!(r#"<g class="room-thing{new}{on}">{}</g>"#, piece(id))
    };
    // The bought thing, or what stood there before it.
    let either = |id: &str, before: &str| one(if has(id) { id } else { before });
    let bought =
        |ids: &[&str]| -> String { ids.iter().filter(|i| has(i)).map(|i| one(i)).collect() };

    let mut out = String::with_capacity(72_000);
    out += &one("walls");
    out += &either("floor", "bare-floor");
    out += &bought(&["club"]);
    out += &either("door", "old-door");
    out += &one("plank");
    out += &bought(&["deed"]);
    for k in p.souvenirs() {
        out += &one(&format!("keep-{}", k.id));
    }
    let nameless = engine::Gang {
        name: "?".into(),
        color: engine::GANG_COLORS[0].into(),
    };
    let gang = p.gang.as_ref().unwrap_or(&nameless);
    out += &name_on_wall(&gang.name, &gang.color, has("neon"));
    out += &bought(&["phone"]);
    out += &either("jukebox", "dryer");
    out += &either("couch", "crates");
    out += &bought(&["bag", "safe", "radio"]);
    out += &one(if has("floor") { "lamps" } else { "bulb" });
    // Dark corners: what stands in front of them is nearer to the player and in the light.
    let light = if has("floor") { "room" } else { "dim" };
    let _ = write!(
        out,
        r#"<rect width="1000" height="860" fill="url(#br-{light})"/>"#
    );
    out += &bought(&["cards", "desk", "bed", "bar"]);
    out += &either("bench", "junk");
    // While something is being carried in, nothing else asks for attention.
    if fresh.is_none() {
        outlines(&mut out, p, lang);
    }
    format!(
        r#"<svg viewBox="0 0 {} {}" aria-hidden="true">{DEFS}{out}</svg>"#,
        SIZE.0, SIZE.1
    )
}

/// What is still to come, the next one in red.
fn outlines(out: &mut String, p: &Player, lang: Lang) {
    let Some(next) = p.room_next().first().map(|t| t.step) else {
        return;
    };
    // The furthest first, so that the next one lies on top.
    for t in things().iter().rev() {
        let ahead = t.step.checked_sub(next);
        let (Some(ahead), Some(at)) = (ahead.filter(|a| *a <= AHEAD), place(&t.id)) else {
            continue;
        };
        if at.outline.is_empty() {
            continue;
        }
        let price = money(lang, t.price(p.difficulty));
        let wide = price.chars().count() as i32 * 22 + 26;
        let (x, y) = (at.tag.0.clamp(wide / 2 + 6, 994 - wide / 2), at.tag.1);
        let class = if ahead == 0 { "next" } else { "later" };
        let _ = write!(
            out,
            r#"<g class="room-ghost {class}"><path class="under" d="{0}"/><path d="{0}"/><rect x="{1}" y="{2}" width="{wide}" height="50"/><text x="{x}" y="{3}">{price}</text></g>"#,
            at.outline,
            x - wide / 2,
            y - 25,
            y + 13,
        );
    }
}

/// What the place has become.
fn room_name(p: &Player, lang: Lang) -> &'static str {
    match p.room.len() {
        0..=4 => lang.of("The back room", "L'arrière-salle"),
        5..=8 => lang.of("The hideout", "Le repaire"),
        9..=11 => lang.of("The lounge", "Le salon"),
        _ => lang.of("The club", "La boîte"),
    }
}

fn next_line(p: &Player, lang: Lang) -> Option<(String, bool)> {
    let next = p.room_next();
    let price = next.first()?.price(p.difficulty);
    let names: Vec<String> = (next.iter().enumerate())
        .map(|(i, t)| {
            let name = lang.pick(&t.name);
            let mut rest = name.chars();
            match rest.next() {
                // "A police radio or a steel door".
                Some(c) if i > 0 => c.to_lowercase().chain(rest).collect(),
                _ => name.to_string(),
            }
        })
        .collect();
    let names = names.join(lang.of(" or ", " ou "));
    Some((format!("{names}, {}", money(lang, price)), p.cash >= price))
}

/// The one way in: a row in the player's file.
#[component]
pub fn RoomRow(
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    open: RwSignal<bool>,
) -> impl IntoView {
    move || {
        let l = lang.get();
        let (name, next) = me.with(|m| {
            let p = &m.as_ref().filter(|m| !m.first_night)?.player;
            Some((room_name(p, l), next_line(p, l)))
        })?;
        Some(view! {
            <button type="button" class="room-row" on:click=move |_| open.set(true)>
                <span>{name}</span>
                {match next {
                    Some((what, ready)) => view! {
                        <b class:ready=ready>{if ready { l.of("Buy: ", "À acheter : ") } else { l.of("Next: ", "Ensuite : ") }}{what}</b>
                    }.into_any(),
                    None => view! { <b>{l.of("Every bit of it is yours.", "Tout est à toi, jusqu'au dernier clou.")}</b> }.into_any(),
                }}
            </button>
        })
    }
}

#[component]
pub fn BackRoom(
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    open: RwSignal<bool>,
) -> impl IntoView {
    // What was just bought, until the player has read about it.
    let fresh = RwSignal::new(None::<String>);
    // What the player touched in the picture.
    let lit = RwSignal::new(None::<String>);
    let turn = RwSignal::new(0usize);
    let paying = RwSignal::new(false);
    let wrong = RwSignal::new(None::<String>);
    let close = move |_| {
        open.set(false);
        fresh.set(None);
        lit.set(None);
        wrong.set(None);
    };
    let buy = Callback::new(move |thing: &'static Thing| {
        let Some(id) = me.with_untracked(|m| m.as_ref().map(|m| m.player.id.clone())) else {
            return;
        };
        if paying.get_untracked() {
            return;
        }
        paying.set(true);
        wrong.set(None);
        lit.set(None);
        fx::cue("spend");
        spawn_local(async move {
            let answer = buy_thing(id, thing.id.clone()).await;
            paying.set(false);
            match answer {
                Ok(v) => {
                    fresh.set(Some(thing.id.clone()));
                    me.set(Some(v));
                    // It lands when the drawing does.
                    set_timeout(
                        move || fx::cue(if thing.id == "club" { "won" } else { "stamp" }),
                        std::time::Duration::from_millis(260),
                    );
                }
                Err(e) => wrong.set(Some(error(lang.get_untracked(), &e.to_string()).into())),
            }
        });
    });
    // Escape closes from anywhere (see game.rs): the next visit starts clean.
    Effect::new(move |_| {
        if !open.get() {
            fresh.set(None);
            lit.set(None);
        }
    });
    let picture = Memo::new(move |_| {
        if !open.get() {
            return String::new();
        }
        let (f, t) = (fresh.get(), lit.get());
        me.with(|m| {
            m.as_ref()
                .map(|m| drawing(&m.player, lang.get(), f.as_deref(), t.as_deref()))
                .unwrap_or_default()
        })
    });
    let shelf = move |_| {
        turn.update(|n| *n += usize::from(lit.with_untracked(|l| l.as_deref() == Some("shelf"))));
        lit.set(Some("shelf".into()));
        fx::cue("tap");
    };

    move || {
        if !open.get() {
            return None;
        }
        Some(view! {
            <div class="room-wash" on:click=close></div>
            <section class="backroom" role="dialog" aria-modal="true" aria-labelledby="room-title">
                <header>
                    <h2 id="room-title">{move || me.with(|m| m.as_ref().map(|m| room_name(&m.player, lang.get())))}</h2>
                    <button type="button" class="room-close" on:click=close>{move || lang.get().of("Close", "Fermer")}</button>
                </header>
                <div class="room-body">
                    <div class="room-side">
                        <div class="room-pic" class:thud=move || fresh.with(Option::is_some)>
                            <div class="room-frame">
                            <div class="room-art" inner_html=move || picture.get()></div>
                            {move || {
                                let l = lang.get();
                                let owned = me.with(|m| m.as_ref().map(|m| m.player.room.clone()).unwrap_or_default());
                                PLACES.iter().filter(|p| owned.iter().any(|o| o == p.id)).map(|p| {
                                    let name = things().iter().find(|t| t.id == p.id).map(|t| l.pick(&t.name).to_string());
                                    view! {
                                        <button type="button" class="room-spot" style=spot(p.spot) aria-label=name
                                            on:click=move |_| { lit.set(Some(p.id.into())); fx::cue("tap"); }></button>
                                    }
                                }).collect_view()
                            }}
                            <button type="button" class="room-spot" style=spot([684.0, 190.0, 176.0, 116.0])
                                aria-label=move || lang.get().of("The shelf", "L'étagère") on:click=shelf></button>
                            </div>
                        </div>
                        <p class="room-caption" class:quiet=move || fresh.with(Option::is_some) aria-live="polite">{move || {
                            let l = lang.get();
                            let what = lit.get();
                            me.with(|m| m.as_ref().map(|m| caption(&m.player, l, what.as_deref(), turn.get())))
                        }}</p>
                    </div>
                    <div class="room-shop">
                        {move || {
                            let l = lang.get();
                            let id = fresh.get()?;
                            let thing = things().iter().find(|t| t.id == id)?;
                            let word = me.with(|m| m.as_ref().and_then(|m| {
                                let year = m.player.life.year;
                                let (who, text) = m.player.room_word(thing)?;
                                let who = cast::find(who)?;
                                Some((who.name(l), who.src_in(year), l.pick(&m.player.says(text)).to_string()))
                            }));
                            Some(view! {
                                <div class="room-new">
                                    <span class="room-stamp">{l.of("Yours", "À toi")}</span>
                                    <h3>{l.pick(&thing.name).to_string()}</h3>
                                    <p>{l.pick(&thing.told).to_string()}</p>
                                    {word.map(|(who, src, text)| view! {
                                        <blockquote>
                                            {src.map(|src| view! { <img src=src alt=""/> })}
                                            <p>{quoted(l, &text)}<cite>{who}</cite></p>
                                        </blockquote>
                                    })}
                                    <button type="button" class="primary" on:click=move |_| { fresh.set(None); fx::cue("tap"); }>
                                        {l.of("Good", "Parfait")}
                                    </button>
                                </div>
                            })
                        }}
                        {move || {
                            if fresh.with(Option::is_some) {
                                return None;
                            }
                            let l = lang.get();
                            me.with(|m| m.as_ref().map(|m| {
                                let p = &m.player;
                                let next = p.room_next();
                                let choice = next.len() > 1;
                                let cash = p.cash;
                                let hard = p.difficulty;
                                let blocked = p.blocked().is_some();
                                view! {
                                    {choice.then(|| view! {
                                        <p class="room-choice">{l.of("Only one of these fits. Choose.", "Il n'y a de la place que pour l'un des deux. Choisis.")}</p>
                                    })}
                                    {next.is_empty().then(|| view! {
                                        <p class="room-choice">{l.of("From one bulb to this. There is nothing left to buy: it's all yours.", "D'une ampoule à ça. Il n'y a plus rien à acheter : tout est à toi.")}</p>
                                    })}
                                    {next.into_iter().map(|t| {
                                        let price = t.price(hard);
                                        let short = price - cash;
                                        let part = (cash.max(0) * 100 / price.max(1)).min(100);
                                        view! {
                                            <article class="room-offer">
                                                <h3>{l.pick(&t.name).to_string()}</h3>
                                                <p>{l.pick(&t.does).to_string()}</p>
                                                {if short > 0 {
                                                    view! {
                                                        <div class="room-saving">
                                                            <span class="room-bar" aria-hidden="true"><i style=format!("width: {part}%")></i></span>
                                                            <b>{money(l, cash)}" / "{money(l, price)}</b>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <button type="button" class="primary" disabled=move || blocked || paying.get()
                                                            on:click=move |_| buy.run(t)>
                                                            {l.of("Buy it", "Acheter")}" · "{money(l, price)}
                                                        </button>
                                                    }.into_any()
                                                }}
                                            </article>
                                        }
                                    }).collect_view()}
                                }
                            }))
                        }}
                        {move || wrong.get().map(|w| view! { <p class="room-wrong" role="alert">{w}</p> })}
                    </div>
                </div>
            </section>
        })
    }
}

fn quoted(l: Lang, text: &str) -> String {
    match l {
        Lang::En => format!("\u{201c}{text}\u{201d}"),
        Lang::Fr => format!("«\u{a0}{text}\u{a0}»"),
    }
}

fn spot([x, y, w, h]: [f64; 4]) -> String {
    format!(
        "left:{:.2}%;top:{:.2}%;width:{:.2}%;height:{:.2}%",
        x / SIZE.0 * 100.0,
        y / SIZE.1 * 100.0,
        w / SIZE.0 * 100.0,
        h / SIZE.1 * 100.0
    )
}

/// The line under the picture: what the player touched, or what to do.
fn caption(p: &Player, l: Lang, what: Option<&str>, turn: usize) -> String {
    let kept = p.souvenirs();
    match what {
        Some("shelf") if kept.is_empty() => l
            .of(
                "An empty shelf. Some things can't be bought.",
                "Une étagère vide. Certaines choses ne s'achètent pas.",
            )
            .into(),
        Some("shelf") => l.pick(&kept[turn % kept.len()].text).into(),
        Some(id) => (things().iter().find(|t| t.id == id))
            .map(|t| format!("{}. {}", l.pick(&t.name), l.pick(&t.does)))
            .unwrap_or_default(),
        None if p.room.is_empty() => l
            .of(
                "Behind the dryers. A bulb, two crates, and it's yours.",
                "Derrière les sèche-linge. Une ampoule, deux caisses, et c'est à toi.",
            )
            .into(),
        None => l
            .of(
                "Touch anything in the room.",
                "Touche ce que tu veux dans la salle.",
            )
            .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whole() -> Player {
        let mut p = Player::default();
        p.room.extend(things().iter().map(|t| t.id.clone()));
        p
    }

    #[test]
    fn everything_for_sale_is_drawn_and_has_its_place() {
        for t in things() {
            assert!(!piece(&t.id).is_empty() || t.id == "neon", "{}", t.id);
            assert!(place(&t.id).is_some(), "{}", t.id);
        }
        for id in ["key", "photo", "letters", "ticket", "postcard", "wedding"] {
            assert!(!piece(&format!("keep-{id}")).is_empty(), "{id}");
        }
        for id in [
            "walls",
            "bare-floor",
            "dryer",
            "crates",
            "bulb",
            "junk",
            "plank",
            "old-door",
            "lamps",
            "neon-frame",
        ] {
            assert!(!piece(id).is_empty(), "{id}");
        }
    }

    #[test]
    fn the_next_thing_hangs_in_outline_with_its_price() {
        let bare = drawing(&Player::default(), Lang::En, None, None);
        assert_eq!(bare.matches("room-ghost next").count(), 1);
        assert!(bare.contains("$40") && bare.contains("$120") && !bare.contains("$600"));
        let done = drawing(&whole(), Lang::Fr, None, None);
        assert!(!done.contains("room-ghost"));
        assert_eq!(done.matches("<g").count(), done.matches("</g>").count());
    }

    #[test]
    fn a_name_is_painted_safely_and_fits_the_wall() {
        let evil = name_on_wall("<script>&", "#c8201a", false);
        assert!(evil.contains("&lt;script&gt;&amp;") && !evil.contains("<script"));
        assert_eq!(
            name_on_wall("Night Shift", "#c8201a", true)
                .matches("<tspan")
                .count(),
            1
        );
        assert_eq!(
            name_on_wall("The Kings of Laundry R", "#c8201a", true)
                .matches("<tspan")
                .count(),
            2
        );
        name_on_wall("ÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉÉ", "#c8201a", true);
    }
}
