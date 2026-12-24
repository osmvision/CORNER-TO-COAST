//! The wall in the precinct: what the police can prove, as cards on a corkboard with red string.
//! A tap opens a card, and the card says every way to take it down with its price.

use engine::{Answer, Clue, Cop, Evidence, Player, ThreatKind, Trait, Way};
use leptos::prelude::*;

use crate::i18n::{self, Lang, money};
use crate::{PlayerView, cast};

/// What the player answered: the card, the way, and who takes the fall.
pub type Reply = (u32, Answer, String);

/// The most cards a board can hang.
const MOST: usize = 5;

/// Where a card hangs, in percent of the board: the middle of its pin. Five cards hang closer.
fn pin(i: usize, five: bool) -> (f32, f32) {
    match (i, five) {
        (0, _) => (22.0, 5.0),
        (1, _) => (78.0, 5.0),
        (2, false) => (22.0, 56.0),
        (3, false) => (78.0, 56.0),
        (2, true) => (17.5, 56.0),
        (3, true) => (82.5, 56.0),
        _ => (50.0, 55.0),
    }
}

/// The drawing on a card, by what it is.
fn sketch(kind: Clue) -> AnyView {
    let art = match kind {
        Clue::Witness => view! {
            <rect width="120" height="64" fill="#2a2f3a"/>
            <rect x="12" y="6" width="96" height="58" fill="#e8b330"/>
            <path d="M12 6h96v58h-96z M60 6v58 M12 34h96" stroke="#0f0e0d" stroke-width="4" fill="none"/>
            <path d="M42 64c0-14 6-19 13-21a13 14 0 1 1 11 0c7 2 13 7 13 21z" fill="#0f0e0d"/>
            <path d="M51 29h7 M63 29h7" stroke="#f6f1e3" stroke-width="3"/>
        }
        .into_any(),
        Clue::Plate => view! {
            <rect width="120" height="64" fill="#8a8578"/>
            <rect x="10" y="12" width="100" height="42" rx="5" fill="#f6f1e3" stroke="#0f0e0d" stroke-width="4"/>
            <circle cx="22" cy="21" r="3" fill="#0f0e0d"/><circle cx="98" cy="21" r="3" fill="#0f0e0d"/>
            <text x="60" y="45" text-anchor="middle" font-size="25" font-weight="900" letter-spacing="1" fill="#0f0e0d" font-family="Georgia, serif">"7K 41"</text>
            <path d="M83 47c8-13 16-5 22-19l3 17z" fill="#8a8578" opacity=".85"/>
        }
        .into_any(),
        Clue::Talker => view! {
            <rect width="120" height="64" fill="#b8ad94"/>
            <rect x="18" y="8" width="84" height="50" rx="4" fill="#0f0e0d"/>
            <rect x="26" y="14" width="68" height="14" fill="#f6f1e3"/>
            <path d="M30 21h44" stroke="#c8201a" stroke-width="3"/>
            <rect x="34" y="33" width="52" height="16" rx="8" fill="#f6f1e3"/>
            <circle cx="44" cy="41" r="5" fill="#0f0e0d"/><circle cx="76" cy="41" r="5" fill="#0f0e0d"/>
            <path d="M44 48h32" stroke="#0f0e0d" stroke-width="2"/>
        }
        .into_any(),
        Clue::Ledger => view! {
            <rect width="120" height="64" fill="#4a3f36"/>
            <path d="M14 8l88-4 4 60H16z" fill="#f6f1e3"/>
            <path d="M22 20h48 M22 30h40 M22 40h52 M22 50h34" stroke="#2a2f3a" stroke-width="3"/>
            <path d="M82 20h14 M82 30h14 M82 40h14" stroke="#c8201a" stroke-width="3"/>
            <ellipse cx="88" cy="50" rx="15" ry="7" fill="none" stroke="#c8201a" stroke-width="3"/>
        }
        .into_any(),
        Clue::Photo => view! {
            <rect width="120" height="64" fill="#6a6f74"/>
            <path d="M0 0h34v44H0z M84 0h36v44H84z" fill="#2a2f3a"/>
            <path d="M8 10h8v9H8z M20 10h8v9h-8z M92 10h8v9h-8z M104 24h8v9h-8z" fill="#e8b330"/>
            <path d="M0 44h120v20H0z" fill="#9a958a"/>
            <g fill="#0f0e0d">
                <circle cx="46" cy="20" r="5"/><path d="M39 27h14v17h-3v13h-4V46h-1v11h-4V44h-2z"/>
                <circle cx="70" cy="18" r="5"/><path d="M63 25h14v19h-3v13h-4V46h-1v11h-4V44h-2z"/>
                <path d="M84 53h22v5H84z"/><circle cx="110" cy="55" r="4"/>
            </g>
            <circle cx="70" cy="18" r="12" fill="none" stroke="#c8201a" stroke-width="3"/>
        }
        .into_any(),
        Clue::Cash => view! {
            <rect width="120" height="64" fill="#8f7a55"/>
            {[(18, 34), (14, 22), (20, 10)].map(|(x, y)| view! {
                <g>
                    <rect x=x y=y width="82" height="24" fill="#a9b88f" stroke="#0f0e0d" stroke-width="3"/>
                    <circle cx={x + 41} cy={y + 12} r="7" fill="#f6f1e3" stroke="#0f0e0d" stroke-width="2"/>
                    <path d=format!("M{} {}h10v24h-10z", x + 12, y) fill="#f6f1e3" opacity=".9"/>
                </g>
            }).collect_view()}
        }
        .into_any(),
    };
    view! { <svg viewBox="0 0 120 64" preserveAspectRatio="xMidYMid slice" aria-hidden="true">{art}</svg> }
        .into_any()
}

fn weeks(l: Lang, n: u64) -> String {
    match n {
        0 | 1 => l.of("1 week", "1 semaine").into(),
        n => format!("{n} {}", l.of("weeks", "semaines")),
    }
}

/// How close the case is, in one sentence.
pub fn state(l: Lang, p: &Player, year: i32) -> String {
    let she = p.case_cop(year) == Cop::Renner;
    let pick = |he: &'static str, her: &'static str| if she { her } else { he };
    if p.case_ready() {
        return l
            .of(
                "The judge has signed. Take one card down and the raid is off.",
                "Le juge a signé. Enlève une seule carte et la descente est annulée.",
            )
            .into();
    }
    match (p.law.board.len(), p.case_left()) {
        (0, n) => l
            .of(
                pick(
                    "Nothing up yet. He needs {n} cards to go to the judge.",
                    "Nothing up yet. She needs {n} cards to go to the judge.",
                ),
                "Rien pour l'instant. Il lui faut {n} cartes pour aller voir le juge.",
            )
            .replace("{n}", &n.to_string()),
        (_, 1) => l
            .of(
                pick(
                    "One more and he goes to the judge.",
                    "One more and she goes to the judge.",
                ),
                pick(
                    "Encore une et il va voir le juge.",
                    "Encore une et elle va voir le juge.",
                ),
            )
            .into(),
        (_, n) => l
            .of(
                pick(
                    "{n} more and he goes to the judge.",
                    "{n} more and she goes to the judge.",
                ),
                pick(
                    "Encore {n} et il va voir le juge.",
                    "Encore {n} et elle va voir le juge.",
                ),
            )
            .replace("{n}", &n.to_string()),
    }
}

/// For the pressure in the top bar: a judge is close, or has signed.
pub fn judge(l: Lang, p: &Player) -> Option<&'static str> {
    let raid = p.threat.is_some_and(|t| t.kind == ThreatKind::Raid);
    if raid {
        Some(l.of("the judge has signed", "le juge a signé"))
    } else if p.case_left() == 1 {
        Some(l.of("one card from the judge", "à une carte du juge"))
    } else {
        None
    }
}

fn way_name(l: Lang, k: Clue, a: Answer) -> &'static str {
    match (a, k) {
        (Answer::Pay, Clue::Witness) => l.of("Pay for the silence", "Payer le silence"),
        (Answer::Pay, Clue::Plate) => l.of("Pay the clerk", "Payer l'employé"),
        (Answer::Pay, Clue::Talker) => l.of("Pay, and forgive", "Payer, et pardonner"),
        (Answer::Pay, Clue::Cash) => l.of("Buy receipts", "Acheter des factures"),
        (Answer::Pay, _) => l.of("Buy the negative", "Acheter le négatif"),
        (Answer::Talk, Clue::Ledger | Clue::Cash) => l.of("Explain it", "Tout expliquer"),
        (Answer::Talk, _) => l.of("Sit down and talk", "S'asseoir et parler"),
        (Answer::Fall, _) => l.of("One of yours takes it", "Un des tiens s'accuse"),
        (Answer::Steal, _) => l.of("Steal it tonight", "La voler cette nuit"),
        (Answer::Cut, _) => l.of("Send them away", "Mettre à la porte"),
    }
}

fn way_line(l: Lang, p: &Player, e: &Evidence, w: &Way) -> String {
    match w.answer {
        Answer::Pay if w.back > 0 => l
            .of(
                "Always works. {n} in 100 come back for more.",
                "Marche toujours. {n} sur 100 reviennent.",
            )
            .replace("{n}", &w.back.to_string()),
        Answer::Pay => l.of("Always works.", "Marche toujours.").into(),
        Answer::Talk => match p.case_talker(e) {
            Some(m) => l
                .of(
                    "{name} does the talking. If it fails, that door is closed.",
                    "{name} s'en charge. Si ça rate, cette porte est fermée.",
                )
                .replace("{name}", &m.name),
            None => {
                let [a, b] = e.kind.fits().map(|t| i18n::trait_name(l, t));
                l.of(
                    "You go yourself. Somebody {a} or {b} would do better.",
                    "Tu y vas toi-même. Quelqu'un de {a} ou {b} ferait mieux.",
                )
                .replace("{a}", a)
                .replace("{b}", b)
            }
        },
        Answer::Fall => l
            .of(
                "{t} in prison. The others will not like it.",
                "{t} en prison. Les autres n'aimeront pas.",
            )
            .replace("{t}", &weeks(l, w.weeks.into())),
        Answer::Steal => l
            .of(
                "You go in at night. If they catch you, one more card.",
                "Tu entres la nuit. Si on t'attrape, une carte de plus.",
            )
            .into(),
        Answer::Cut => l
            .of(
                "Out of the crew for good. The words leave too.",
                "Hors de l'équipe pour toujours. Les mots partent aussi.",
            )
            .into(),
    }
}

fn price(l: Lang, w: &Way) -> String {
    match (w.cash, w.energy) {
        (0, 0) => l.of("Free", "Gratuit").into(),
        (0, n) => format!("⚡{n}"),
        (c, _) => money(l, c),
    }
}

/// One card in full: what it says, how long it stays warm, and the ways out.
#[allow(clippy::too_many_arguments)]
fn open_card(
    l: Lang,
    m: &PlayerView,
    e: &Evidence,
    locked: bool,
    open: RwSignal<Option<u32>>,
    choosing: RwSignal<bool>,
    on_case: Callback<Reply>,
) -> AnyView {
    let p = &m.player;
    let id = e.id;
    let warm = match p.case_cold_in(e) {
        Some(n) => l
            .of(
                "Leave it alone and it goes cold in about {t}.",
                "Sans rien faire, elle refroidit dans {t} environ.",
            )
            .replace("{t}", &weeks(l, n.into())),
        None if p.case_ready() => l
            .of(
                "The judge has it: it will not go cold now.",
                "Le juge l'a en main : elle ne refroidira plus.",
            )
            .into(),
        None => l
            .of(
                "It will not go cold while your heat is over {n}.",
                "Elle ne refroidit pas tant que ta pression dépasse {n}.",
            )
            .replace("{n}", &engine::TOO_HOT.to_string()),
    };
    let ways = (p.case_ways(e, m.tick).into_iter())
        .map(|w| {
            let answer = w.answer;
            let line =
                (w.block.as_ref()).map_or_else(|| way_line(l, p, e, &w), |b| l.pick(b).to_string());
            let sure = w.chance >= 100;
            view! {
                <button type="button" class="street-move" disabled=locked || w.block.is_some()
                    on:click=move |_| if answer == Answer::Fall {
                        choosing.set(true);
                    } else {
                        on_case.run((id, answer, String::new()));
                    }>
                    <b>{way_name(l, e.kind, answer)}</b>
                    <em>{(!sure).then(|| format!("{}\u{202f}%", w.chance))}</em>
                    <small>{line}</small>
                    <span>{price(l, &w)}</span>
                </button>
            }
        })
        .collect_view();
    let people = (p.fall_guys().into_iter())
        .map(|c| {
            let name = c.name.clone();
            let trait_: Trait = c.trait_;
            view! {
                <button type="button" class="street-move" disabled=locked
                    on:click=move |_| on_case.run((id, Answer::Fall, name.clone()))>
                    <b>{c.name.clone()}</b>
                    <em>{c.loyalty}</em>
                    <small>{i18n::trait_name(l, trait_)}</small>
                    <span>{l.of("loyalty", "loyauté")}</span>
                </button>
            }
        })
        .collect_view();
    let when = i18n::day(l, &engine::date_at(e.tick));
    view! {
        <article class="case-open">
            <button type="button" class="case-back" on:click=move |_| if choosing.get_untracked() {
                choosing.set(false);
            } else {
                open.set(None);
            }>{l.of("Back", "Retour")}</button>
            <div class="case-sheet">
                <div class="case-art">{sketch(e.kind)}</div>
                <h3>{l.pick(&e.title).to_string()}</h3>
                <p class="case-where">{l.pick(&e.place).to_string()}<br/>{when}</p>
                <p class="case-text">{l.pick(&e.text).to_string()}</p>
                <p class="case-warm">{warm}</p>
            </div>
            {move || choosing.get().then(|| view! {
                <p class="case-ask">{l.of("Who says it was them?", "Qui va s'accuser ?")}</p>
            })}
            <div class="case-ways" class:hide=move || choosing.get()>{ways}</div>
            <div class="case-ways" class:hide=move || !choosing.get()>{people}</div>
        </article>
    }
    .into_any()
}

/// The board itself: the player in the middle, a string to every card, an outline for each one
/// still missing.
fn board(l: Lang, p: &Player, open: RwSignal<Option<u32>>) -> AnyView {
    let needs = p.case_needs().max(p.law.board.len()).min(MOST);
    let five = needs == MOST;
    // The pin on the player's own picture, where every string starts.
    let from = if five { 41.0 } else { 34.0 };
    let strings = (0..p.law.board.len().min(MOST))
        .map(|i| {
            let (x, y) = pin(i, five);
            view! {
                <path d=format!("M50 {from} Q{} {} {x} {y}", (50.0 + x) / 2.0, (from + y) / 2.0 + 4.0) vector-effect="non-scaling-stroke"/>
            }
        })
        .collect_view();
    let slots = (0..needs)
        .map(|i| match p.law.board.get(i) {
            Some(e) => {
                let id = e.id;
                let hot = p.case_cold_in(e).is_none();
                view! {
                    <button type="button" class=format!("case-card c{i}") class:warm=hot on:click=move |_| open.set(Some(id))>
                        <span class="case-art">{sketch(e.kind)}</span>
                        <b>{l.pick(&e.title).to_string()}</b>
                    </button>
                }
                .into_any()
            }
            None => view! { <i class=format!("case-card c{i} none") aria-hidden="true"></i> }.into_any(),
        })
        .collect_view();
    let face = format!("/cast/{}.webp", p.identity.portrait);
    view! {
        <div class="case-wall" class:five=five>
            <div class="case-you" aria-hidden="true"><img src=face alt=""/></div>
            {slots}
            <svg class="case-strings" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">{strings}</svg>
        </div>
    }
    .into_any()
}

/// Everything about the case in the precinct of the player's own city.
#[component]
pub fn CaseWall(
    view: PlayerView,
    year: i32,
    lang: Lang,
    on_case: Callback<Reply>,
) -> impl IntoView {
    let l = lang;
    let open = RwSignal::new(None::<u32>);
    let choosing = RwSignal::new(false);
    let locked = view.situation.is_some() || view.first_night || view.player.in_prison();
    let cop = view.player.case_cop(year);
    let (name, face) = match cop {
        Cop::Brody => (
            "Hal Brody",
            cast::find("brody").and_then(|m| m.src_in(year)),
        ),
        // Nobody ever sees her face: the lamp is turned the other way.
        Cop::Renner => (l.of("Detective Renner", "L'inspectrice Renner"), None),
    };
    let said = l.pick(&view.player.case_line(year)).to_string();
    let inside = (view.player.law.inside.iter())
        .map(|i| {
            let left = i
                .until
                .saturating_sub(view.tick)
                .div_ceil(engine::TICKS_PER_WEEK);
            format!("{}, {}", i.member.name, weeks(l, left))
        })
        .collect::<Vec<_>>()
        .join(" · ");
    let line = state(l, &view.player, year);
    move || {
        let p = &view.player;
        if let Some(e) = open
            .get()
            .and_then(|id| p.law.board.iter().find(|e| e.id == id))
        {
            return open_card(l, &view, e, locked, open, choosing, on_case);
        }
        choosing.set(false);
        view! {
            <div class="case">
                <div class="case-says">
                    {match face.clone() {
                        Some(src) => view! { <img src=src alt=""/> }.into_any(),
                        None => view! { <svg viewBox="0 0 64 64" aria-hidden="true"><rect width="64" height="64" fill="#0f0e0d"/><path d="M40 12L-6 64H70V20z" fill="#e8b330"/><path d="M34 6l18-4 10 16-26 4z" fill="#c8201a"/><path d="M10 64c0-13 5-17 13-19a10 12 0 1 1 11 0c8 2 13 6 13 19z" fill="#0f0e0d"/></svg> }.into_any(),
                    }}
                    <p><b>{name}</b>{said.clone()}</p>
                </div>
                {board(l, p, open)}
                <p class="case-state" class:signed=p.case_ready()>{line.clone()}</p>
                {(!inside.is_empty()).then(|| view! {
                    <p class="case-inside"><b>{l.of("Inside for you", "En prison pour toi")}</b>{inside.clone()}</p>
                })}
            </div>
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player() -> Player {
        let mut w = engine::starting_world(3).unwrap();
        let city = w.cities[0].id.clone();
        w.join("law-test-0001", "Rosa", "", &city).unwrap();
        w.players[0].clone()
    }

    #[test]
    fn the_page_always_says_how_close_the_judge_is() {
        let p = player();
        for l in [Lang::En, Lang::Fr] {
            for year in [1981, 2003] {
                let line = state(l, &p, year);
                assert!(line.contains('4') && !line.contains('{'), "{line}");
            }
            assert_eq!(judge(l, &p), None);
        }
    }

    #[test]
    fn every_way_out_has_a_name_and_a_price() {
        let p = player();
        for kind in [
            Clue::Witness,
            Clue::Plate,
            Clue::Talker,
            Clue::Ledger,
            Clue::Photo,
            Clue::Cash,
        ] {
            let e = Evidence {
                id: 1,
                kind,
                title: Default::default(),
                text: Default::default(),
                place: Default::default(),
                who: String::new(),
                tick: 0,
                trail: 5,
                deaf: false,
            };
            let ways = p.case_ways(&e, 0);
            assert!((2..=3).contains(&ways.len()));
            for w in ways {
                for l in [Lang::En, Lang::Fr] {
                    assert!(!way_name(l, kind, w.answer).is_empty());
                    let line = way_line(l, &p, &e, &w);
                    assert!(!line.contains('{') && !price(l, &w).is_empty(), "{line}");
                }
            }
        }
    }
}
