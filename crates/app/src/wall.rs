//! The Wall: the last front page of every life the player finished, and a blank one for each ending
//! nobody has reached yet. It opens from the lives menu and at the end of a life, where the new page
//! goes up, the life leaves one keepsake, and the next life is one tap away.
//!
//! Phone first: two pages side by side, a page opens with a tap, and nothing needs hover.

use engine::{FrontPage, Keepsake, Player, Wall, endings, gendered, keepsake, keepsakes};
use leptos::{prelude::*, task::spawn_local};

use crate::i18n::Lang;
use crate::lives::start_fresh;
use crate::{LIFE_SLOTS, erase_life, list_lives, pick_life, read_wall};

/// What the menu, the end of a life and the join screen share of the wall.
#[derive(Clone, Copy)]
pub struct WallDesk {
    pid: RwSignal<Option<String>>,
    wall: RwSignal<Option<Wall>>,
    open: RwSignal<bool>,
    /// The last front page has been read: it goes up on the wall.
    after: RwSignal<bool>,
}

impl WallDesk {
    pub fn new(pid: RwSignal<Option<String>>) -> Self {
        WallDesk {
            pid,
            wall: RwSignal::new(None),
            open: RwSignal::new(false),
            after: RwSignal::new(false),
        }
    }

    /// Reads the wall again: another life may have ended since.
    fn load(self) {
        let Some(id) = self.pid.get_untracked() else {
            self.wall.set(Some(Wall::default()));
            return;
        };
        spawn_local(async move {
            if let Ok(w) = read_wall(id).await {
                self.wall.set(Some(w));
            }
        });
    }

    pub fn turn_page(self) {
        self.after.set(true);
    }

    pub fn is_open(self) -> bool {
        self.open.get()
    }

    /// Closes the wall; `false` when it was not open.
    pub fn close(self) -> bool {
        let was = self.open.get_untracked();
        if was {
            self.open.set(false);
        }
        was
    }

    pub fn pinning(self) -> bool {
        self.after.get()
    }
}

fn desk() -> WallDesk {
    use_context::<WallDesk>().expect("the game provides the wall")
}

fn count_line(l: Lang, w: &Wall) -> String {
    l.of("{n} of {all}", "{n} sur {all}")
        .replace("{n}", &w.reached().to_string())
        .replace("{all}", &endings().len().to_string())
}

/// A text of the page, for the life it tells.
fn say(l: Lang, p: &FrontPage, text: &engine::Text) -> String {
    let filled = l
        .pick(text)
        .replace("{city}", &p.city)
        .replace("{power}", l.pick(&p.power));
    gendered(&l.contract(filled), p.gender)
}

fn title(l: Lang, p: &FrontPage) -> String {
    engine::ending(&p.ending).map_or_else(String::new, |e| say(l, p, &e.title))
}

/// The keepsakes as ink drawings, on a 48 by 48 sheet.
fn drawing(id: &str) -> &'static str {
    match id {
        "apron" => "M17 6v10M31 6v10M17 6h14M12 16h24l3 26H9zM17 25h14v8H17z",
        "fountain_pen" => "M8 40l5-15L31 7l10 10-18 18zM8 40l10-10M13 25l10 10M27 11l10 10",
        "place_card" => "M5 38l7-26h27l-7 26zM39 12l6 22-13 4M15 25h14",
        "candle" => "M18 20h12v22H18zM24 20v-4M24 4c5 6 4 12 0 12s-5-6 0-12zM11 42h26",
        "badge" => {
            "M24 5l14 5v13c0 10-7 16-14 20-7-4-14-10-14-20V10zM24 14l2.4 6.2 6.6.3-5.2 4.1 1.8 6.4-5.6-3.7-5.6 3.7 1.8-6.4-5.2-4.1 6.6-.3z"
        }
        "green_ledger" => "M10 6h27v36H10zM16 6v36M21 14h11M21 20h11M21 26h7",
        "notebook" => "M11 9h26v33H11zM16 5v8M24 5v8M32 5v8M16 21h16M16 28h16M16 35h9",
        "ticket_punch" => "M5 13h24a9 9 0 019 9H16L5 18zM17 22l13 20M29 22l11 17M12 13v6",
        "pencil" => "M8 40l3-11L31 9l8 8-20 20zM11 29l8 8M27 13l8 8M8 40l5-1.5-3.5-3.5z",
        "bracelet" => {
            "M24 9c12 0 18 5 18 11s-6 11-18 11S6 26 6 20 12 9 24 9zM24 15c8 0 12 2 12 5s-4 5-12 5-12-2-12-5 4-5 12-5zM16 28h16v11H16zM20 34h8"
        }
        "bus_ticket" => "M4 13h40v8a3 3 0 000 6v8H4v-8a3 3 0 000-6zM31 13v22M10 21h14M10 27h9",
        "school_photo" => {
            "M9 4h30v40H9zM14 9h20v24H14zM24 13a4.5 4.5 0 110 9 4.5 4.5 0 010-9zM16 33c1-6 4-8 8-8s7 2 8 8"
        }
        _ => {
            "M16 7a9 9 0 110 18 9 9 0 010-18zM16 13a3 3 0 110 6 3 3 0 010-6zM22 22l18 19M32 32l5-4M36 37l5-4"
        }
    }
}

fn object(id: &str) -> impl IntoView + use<> {
    view! {
        <svg class="keepsake-art" viewBox="0 0 48 48" width="48" height="48" aria-hidden="true">
            <path d=drawing(id)/>
        </svg>
    }
}

/// Who it was, in the colours of their gang.
fn byline(l: Lang, p: &FrontPage) -> impl IntoView + use<> {
    let gang = (p.gang.as_ref())
        .map(|g| view! { <i style=format!("--of-gang: {}", g.color)>{g.name.clone()}</i> });
    view! {
        <span class="who">
            <b>{p.name.clone()}</b>
            {gang}
            <span>{format!("{} · {} {}", p.year, p.age, l.of("y/o", "ans"))}</span>
        </span>
    }
}

/// A front page seen from across the room.
fn small_page(l: Lang, p: &FrontPage) -> impl IntoView + use<> {
    view! {
        <span class="mast" aria-hidden="true">"The Daily Ledger"</span>
        <b class="head">{title(l, p)}</b>
        <span class="row">
            <img src=format!("/cast/{}.webp", p.portrait) alt="" width="56" height="62"/>
            {byline(l, p)}
        </span>
    }
}

/// The door to the wall in the lives menu.
#[component]
pub fn WallButton(lang: RwSignal<Lang>) -> impl IntoView {
    let desk = desk();
    desk.load();
    view! {
        <button type="button" class="wall-door" on:click=move |_| desk.open.set(true)>
            <b>{move || lang.get().of("The Wall", "Le Mur")}</b>
            <span>{move || {
                let l = lang.get();
                desk.wall.with(|w| w.as_ref().map(|w| {
                    format!("{} {}", count_line(l, w), l.of("endings", "fins"))
                }))
            }}</span>
        </button>
    }
}

/// The whole wall, over whatever opened it.
#[component]
pub fn WallSheet(lang: RwSignal<Lang>) -> impl IntoView {
    let desk = desk();
    let reading = RwSignal::new(None::<FrontPage>);
    Effect::new(move |_| {
        if desk.open.get() {
            reading.set(None);
            desk.load();
        }
    });
    let pages = move |l: Lang, w: &Wall| {
        // What the player earned comes first, the newest on top; then what is still out there.
        let mut done: Vec<&FrontPage> = Vec::new();
        for p in w.pages.iter().rev() {
            if done.iter().all(|d| d.ending != p.ending) {
                done.push(p);
            }
        }
        let blank = endings()
            .iter()
            .filter(|e| done.iter().all(|d| d.ending != e.id))
            .filter_map(|e| engine::ending_hint(&e.id))
            .map(|hint| {
                view! {
                    <li class="page blank">
                        <span class="mast" aria-hidden="true">"The Daily Ledger"</span>
                        <span class="print" aria-hidden="true"></span>
                        <em>{l.pick(hint).to_string()}</em>
                    </li>
                }
            })
            .collect_view();
        let done = done
            .into_iter()
            .map(|p| {
                let times = w.pages.iter().filter(|q| q.ending == p.ending).count();
                let page = p.clone();
                view! {
                    <li>
                        <button type="button" class="page" on:click=move |_| reading.set(Some(page.clone()))>
                            {small_page(l, p)}
                            {(times > 1).then(|| view! { <span class="times">{format!("×{times}")}</span> })}
                        </button>
                    </li>
                }
            })
            .collect_view();
        view! { <ol class="wall-pages">{done}{blank}</ol> }
    };
    let shelf = move |l: Lang, w: &Wall| {
        let owned: Vec<&Keepsake> = keepsakes().iter().filter(|k| w.owns(&k.id)).collect();
        (!owned.is_empty()).then(|| {
            let list = owned
                .iter()
                .map(|k| {
                    view! {
                        <li>
                            {object(&k.id)}
                            <span><b>{l.pick(&k.name).to_string()}</b>{l.pick(&k.memory).to_string()}</span>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <h3>{l.of("What your lives left behind", "Ce que tes vies ont laissé")}</h3>
                <ul class="keepsakes">{list}</ul>
            }
        })
    };
    move || {
        if !desk.open.get() {
            return None;
        }
        let l = lang.get();
        if let Some(p) = reading.get() {
            let body = engine::ending(&p.ending).map(|e| say(l, &p, &e.body));
            let left = keepsake(&p.keepsake);
            return Some(view! {
                <div class="wall-backdrop reading">
                    <article class="life-card front ending" role="dialog" aria-modal="true" aria-labelledby="page-title">
                        <p class="masthead">"The Daily Ledger"</p>
                        <h2 id="page-title">{title(l, &p)}</h2>
                        <div class="page-who">
                            <img src=format!("/cast/{}.webp", p.portrait) alt="" width="72" height="80"/>
                            {byline(l, &p)}
                        </div>
                        <p>{body}</p>
                        {left.map(|k| view! { <Left k lang/> })}
                        <p class="road">{l.pick(&p.road).to_string()}</p>
                        <div class="life-choices">
                            <button type="button" class="go" on:click=move |_| reading.set(None)>{l.of("Back to the wall", "Retour au mur")}</button>
                        </div>
                    </article>
                </div>
            }
            .into_any());
        }
        Some(view! {
            <div class="wall-backdrop">
                <section class="wall-sheet" role="dialog" aria-modal="true" aria-labelledby="wall-title">
                    <header>
                        <h2 id="wall-title">{l.of("The Wall", "Le Mur")}</h2>
                        <p>{move || desk.wall.with(|w| w.as_ref().map(|w| count_line(l, w)))}</p>
                    </header>
                    <div class="wall-body">
                        {move || desk.wall.with(|w| w.as_ref().map(|w| view! { {pages(l, w)} {shelf(l, w)} }))}
                    </div>
                    <button type="button" class="back-ink" on:click=move |_| desk.open.set(false)>{l.of("Close", "Fermer")}</button>
                </section>
            </div>
        }
        .into_any())
    }
}

/// The object a life left, with its one memory.
#[component]
fn Left(k: &'static Keepsake, lang: RwSignal<Lang>) -> impl IntoView {
    view! {
        <div class="left-behind">
            {object(&k.id)}
            <p>
                <small>{move || lang.get().of("What's left of it", "Ce qu'il en reste")}</small>
                <b>{move || lang.get().pick(&k.name).to_string()}</b>
                <span>{move || lang.get().pick(&k.memory).to_string()}</span>
            </p>
        </div>
    }
}

/// After the last front page: it goes up on the wall, and the next life is offered at once.
#[component]
pub fn AfterLife(
    lang: RwSignal<Lang>,
    show_end: RwSignal<bool>,
    show_lives: RwSignal<bool>,
) -> impl IntoView {
    let desk = desk();
    desk.load();
    let busy = RwSignal::new(false);
    // Every slot holds a life: one of them has to make room, and the player says which.
    let full = RwSignal::new(false);
    let page = Memo::new(move |_| {
        desk.wall.with(|w| {
            let w = w.as_ref()?;
            let now = w.now.as_ref()?;
            w.pages.iter().find(|p| p.life == *now).cloned()
        })
    });
    let again = move |_| {
        let Some(id) = desk.pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        spawn_local(async move {
            if let Ok(l) = list_lives(id.clone()).await {
                let free = (1..=LIFE_SLOTS).find(|n| l.lives.iter().all(|s| s.slot != *n));
                let ready = match free {
                    Some(slot) => pick_life(id, slot).await.is_ok(),
                    None if full.get_untracked() => erase_life(id, l.chosen).await.is_ok(),
                    None => {
                        full.set(true);
                        false
                    }
                };
                if ready {
                    start_fresh();
                    return;
                }
            }
            busy.set(false);
        });
    };
    let close = move || {
        show_end.set(false);
        desk.after.set(false);
    };
    view! {
        <div class="life-backdrop">
            <section class="life-card after-life" role="dialog" aria-modal="true" aria-labelledby="after-title">
                <h2 id="after-title">{move || lang.get().of("One more on the wall", "Une de plus sur le mur")}</h2>
                {move || page.get().map(|p| {
                    let l = lang.get();
                    view! {
                        <div class="pinning">
                            <div class="page">{small_page(l, &p)}</div>
                            <p class="tally">
                                <b>{desk.wall.with(|w| w.as_ref().map(|w| count_line(l, w)))}</b>
                                {l.of("endings found", "fins trouvées")}
                            </p>
                        </div>
                        {keepsake(&p.keepsake).map(|k| view! { <Left k lang/> })}
                        <p class="road">{l.pick(&p.road).to_string()}</p>
                    }
                })}
                {move || full.get().then(|| view! {
                    <p class="no-room" role="status">{lang.get().of(
                        "Three lives, no room left. This one can go: its page and its keepsake stay.",
                        "Trois vies, plus de place. Celle-ci peut partir : sa page et son souvenir restent.",
                    )}</p>
                })}
                <div class="life-choices">
                    <button type="button" class="go" disabled=move || busy.get() on:click=again>
                        {move || if full.get() {
                            lang.get().of("Let it go. A new life.", "La laisser partir. Une nouvelle vie.")
                        } else {
                            lang.get().of("Live another life", "Vivre une autre vie")
                        }}
                    </button>
                    {move || full.get().then(|| view! {
                        <button type="button" on:click=move |_| { close(); show_lives.set(true); }>
                            {lang.get().of("Choose which life goes", "Choisir quelle vie part")}
                        </button>
                    })}
                    <button type="button" on:click=move |_| desk.open.set(true)>{move || lang.get().of("See the whole wall", "Voir tout le mur")}</button>
                    <button type="button" on:click=move |_| close()>{move || lang.get().of("Look at the city one last time", "Regarder la ville une dernière fois")}</button>
                </div>
            </section>
        </div>
    }
}

/// What to put in the pocket of the life about to begin: one keepsake the player owns, or nothing.
/// Not there at all before the first life is over.
#[component]
pub fn PocketPicker(lang: RwSignal<Lang>, value: RwSignal<String>) -> impl IntoView {
    let desk = desk();
    desk.load();
    let owned = Memo::new(move |_| {
        desk.wall.with(|w| {
            w.as_ref().map_or_else(Vec::new, |w| {
                (keepsakes().iter().map(|k| k.id.clone()))
                    .filter(|id| w.owns(id))
                    .collect::<Vec<_>>()
            })
        })
    });
    let option = move |id: String| {
        let (mine, checked, set) = (id.clone(), id.clone(), id.clone());
        view! {
            <button type="button" role="radio" class="pick"
                tabindex=move || if value.with(|v| *v == mine) { "0" } else { "-1" }
                aria-checked=move || value.with(|v| *v == checked).to_string()
                on:click=move |_| value.set(set.clone())>
                {keepsake(&id).map(|_| object(&id))}
                <b>{move || {
                    let l = lang.get();
                    keepsake(&id).map_or(l.of("Nothing", "Rien").to_string(), |k| l.pick(&k.name).to_string())
                }}</b>
            </button>
        }
    };
    move || {
        let owned = owned.get();
        (!owned.is_empty()).then(|| view! {
            <fieldset class="pocket-pick">
                <legend>{move || lang.get().of("In your pocket", "Dans ta poche")}</legend>
                <div class="pocket-row" role="radiogroup" aria-label=move || lang.get().of("In your pocket", "Dans ta poche")>
                    {option(String::new())}
                    {owned.into_iter().map(option).collect_view()}
                </div>
                <p class="pocket-line" aria-live="polite">{move || {
                    let l = lang.get();
                    value.with(|v| keepsake(v)).map_or_else(
                        || l.of(
                            "Something from another life can come along. It changes how the story starts.",
                            "Un objet d'une autre vie peut venir avec toi. Il change le début de l'histoire.",
                        ).to_string(),
                        |k| l.pick(&k.pocket).to_string(),
                    )
                }}</p>
            </fieldset>
        })
    }
}

/// The keepsake in play, in the player's file.
pub fn pocket(l: Lang, p: &Player) -> Option<impl IntoView + use<>> {
    let k = p.keepsake()?;
    Some(view! {
        <p class="pocket">
            {object(&k.id)}
            <span><b>{l.pick(&k.name).to_string()}</b>{l.pick(&k.memory).to_string()}</span>
        </p>
    })
}
