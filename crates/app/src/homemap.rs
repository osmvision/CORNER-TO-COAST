//! The home view: the map opens on the player's own streets (public/js/home.js). What it shows, the
//! buttons that go from the streets to the country and back, and the news that plays out on it: a
//! corner that changes hands, somebody who leaves, the map that opens up.

use std::collections::VecDeque;
use std::time::Duration;

use engine::{Holder, Player, Reach, Tone};
use leptos::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::hood::title;
use crate::i18n::{Lang, money};
use crate::map3d::{dive_json, fx, rivals};
use crate::{PlayerView, WorldView, cast, street};

/// A corner nobody holds.
const PALE: &str = "#efe6d0";
/// Black paint would be a hole in the street: a little lighter, it still reads as black.
const BLACK: (&str, &str) = ("#23211e", "#3d3934");
const RED: &str = "#c8201a";

#[derive(Serialize)]
struct Pin {
    id: &'static str,
    district: &'static str,
    label: String,
    holder: &'static str,
    /// Who holds it, by name; empty when nobody does.
    who: String,
    ink: String,
    contested: bool,
    next: bool,
    take: i64,
    pay: String,
    free: &'static str,
}

fn gang_ink(p: &Player) -> &str {
    match p.gang.as_ref().map(|g| &*g.color) {
        Some(c) if c == BLACK.0 => BLACK.1,
        Some(c) => c,
        None => RED,
    }
}

/// Who holds a corner, by name and colour. The rail yards are the Odells', whichever gang they answer to.
fn keeper(w: &WorldView, p: &Player, l: Lang, h: Holder, district: &str) -> (String, String) {
    match h {
        Holder::You => (
            (p.gang.as_ref()).map_or_else(|| l.of("You", "Toi").into(), |g| g.name.clone()),
            gang_ink(p).into(),
        ),
        Holder::Open => (String::new(), PALE.into()),
        Holder::Owner => w.gang(&p.city).map_or_else(
            || (String::new(), "#777777".into()),
            |g| (l.pick(&g.name).to_string(), g.ink.clone()),
        ),
        Holder::Rival => {
            let gang = rivals(w, &p.city).first().copied();
            let ink = gang.map_or("#777777".into(), |g| g.ink.clone());
            let who = match gang {
                _ if district == "yards" => "Odell".into(),
                Some(g) => l.pick(&g.name).to_string(),
                None => l.of("A rival crew", "Une bande rivale").into(),
            };
            (who, ink)
        }
    }
}

fn pins(w: &WorldView, p: &Player, l: Lang) -> Vec<Pin> {
    let next = p.goal_corner().map(|c| &*c.id);
    engine::corners()
        .iter()
        .map(|c| {
            let h = p.holder(&c.id);
            let (who, ink) = keeper(w, p, l, h, &c.district);
            Pin {
                id: &c.id,
                district: &c.district,
                label: title(l, c),
                holder: match h {
                    Holder::You => "you",
                    Holder::Owner => "owner",
                    Holder::Rival => "rival",
                    Holder::Open => "open",
                },
                who,
                ink,
                contested: p.contested.as_deref() == Some(c.id.as_str()),
                next: next == Some(&*c.id),
                take: p.take_of(&c.id),
                pay: money(l, p.take_of(&c.id)),
                free: l.of("Free", "Libre"),
            }
        })
        .collect()
}

/// Everything the home view draws: the player's city as `dive_json` gives it, and their streets.
/// `open` is how far the map has opened so far.
fn home_json(w: &WorldView, m: &PlayerView, l: Lang, open: Reach) -> Option<String> {
    let p = &m.player;
    let places = street::places(w, Some(m), &p.city, l);
    let mut v: serde_json::Value =
        serde_json::from_str(&dive_json(w, &p.city, l, p.heat, places)?).ok()?;
    v["corners"] = serde_json::to_value(pins(w, p, l)).ok()?;
    v["districts"] = engine::districts()
        .iter()
        .map(|d| json!({"id": d.id, "name": l.pick(&d.name)}))
        .collect();
    let name = (p.gang.as_ref()).map_or(l.of("My streets", "Mes rues"), |g| &*g.name);
    v["home"] = json!({
        "lang": l.of("en", "fr"),
        "ink": gang_ink(p),
        "reach": open as u8,
        "tag": format!("{name} · {}/{}", p.owned(), engine::corners().len()),
        "next": l.of("Your next step", "Ta prochaine étape"),
    });
    serde_json::to_string(&v).ok()
}

/// Something that happened to the player's streets, shown one at a time.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// A corner taken: the map alone tells it, the Ledger's line is already on screen.
    Won(String),
    Lost(String, String),
    /// Somebody left the crew: who says it, and the line.
    Gone(&'static str, String),
    Opened(Reach),
}

impl News {
    pub fn line(&self) -> Option<&str> {
        match self {
            News::Lost(_, line) | News::Gone(_, line) => Some(line),
            _ => None,
        }
    }
}

/// What changed on the player's streets between two looks. The Ledger's own words are used when it
/// has some; `fill` puts the names in them.
pub fn changes(was: &Player, now: &Player, l: Lang, fill: impl Fn(&str) -> String) -> Vec<News> {
    // Another life, or an heir's first day: these are not changes, it is another story.
    if was.id != now.id || was.life.generation != now.life.generation || now.campaign_over() {
        return Vec::new();
    }
    let said = |name: &engine::Text| {
        (now.ledger.iter().rev())
            .take_while(|e| was.ledger.last() != Some(e))
            .find(|e| e.tone != Tone::Good && e.text.en.contains(&name.en))
            .map(|e| fill(l.pick(&e.text)))
    };
    let mut out = Vec::new();
    for c in engine::corners() {
        match (was.holder(&c.id), now.holder(&c.id)) {
            (a, Holder::You) if a != Holder::You && !now.in_first_night() => {
                out.push(News::Won(c.id.clone()))
            }
            (Holder::You, b) if b != Holder::You => {
                let line = said(&c.name).unwrap_or_else(|| {
                    let text = if b == Holder::Open {
                        l.of(
                            "You lost {corner}. Nobody holds it now.",
                            "Coin perdu : {corner}. Plus personne ne le tient.",
                        )
                    } else {
                        l.of(
                            "You lost {corner}. Others stand there now.",
                            "Coin perdu : {corner}. D'autres y sont maintenant.",
                        )
                    };
                    text.replace("{corner}", l.pick(&c.name))
                });
                out.push(News::Lost(c.id.clone(), line));
            }
            _ => {}
        }
    }
    for m in &was.crew {
        // In a cell, at the head of a city or of an attack: away, not gone.
        let away = (now.law.inside.iter()).any(|i| i.member.name == m.name)
            || (now.empire.holds.iter())
                .any(|h| h.chief.as_ref().is_some_and(|c| c.name == m.name))
            || (now.empire.war.as_ref()).is_some_and(|w| w.lead.name == m.name);
        if away || now.crew.iter().any(|n| n.name == m.name) {
            continue;
        }
        let name = engine::Text {
            en: m.name.clone(),
            fr: m.name.clone(),
        };
        let line = said(&name).unwrap_or_else(|| {
            l.of(
                "{name} is not in your crew any more. People left: {n}.",
                "{name} n'est plus dans ton équipe. Il te reste : {n}.",
            )
            .replace("{name}", &m.name)
            .replace("{n}", &now.crew.len().to_string())
        });
        let face = (cast::crew(&m.name))
            .filter(|c| c.face)
            .map_or("pops", |c| c.id);
        out.push(News::Gone(face, line));
    }
    if now.reach() > was.reach() {
        out.push(News::Opened(now.reach()));
    }
    out
}

/// The home view's own state, as the rest of the page sees it.
#[derive(Clone, Copy)]
pub struct Home {
    /// The streets are on screen (then `dive` holds the player's city).
    pub on: RwSignal<bool>,
    /// What the map shows: streets, city, region, country or world.
    pub view: RwSignal<String>,
    news: RwSignal<VecDeque<News>>,
    playing: RwSignal<bool>,
    open: RwSignal<Option<Reach>>,
}

impl Home {
    pub fn new() -> Home {
        Home {
            on: RwSignal::new(false),
            view: RwSignal::new("country".into()),
            news: RwSignal::new(VecDeque::new()),
            playing: RwSignal::new(false),
            open: RwSignal::new(None),
        }
    }

    /// Queues what happened. A corner won plays by itself, as soon as the map is in view.
    pub fn tell(self, list: Vec<News>) {
        for n in &list {
            if let News::Won(id) = n {
                fx::corner_news(id, "won");
            }
        }
        let rest: Vec<News> = (list.into_iter())
            .filter(|n| !matches!(n, News::Won(_)))
            .collect();
        if !rest.is_empty() {
            self.news.update(|q| q.extend(rest));
        }
    }

    /// Something is still to be shown on the map: the next scene waits.
    pub fn telling(self, calm: bool) -> bool {
        self.playing.get() || (calm && self.news.with(|q| !q.is_empty()))
    }

    /// Keeps the streets as the player's game stands, and plays the news while `calm`. `loaded` is
    /// `None` until the map is there, then says whether the player's life was read.
    pub fn run(
        self,
        me: RwSignal<Option<PlayerView>>,
        world: Signal<Option<WorldView>>,
        lang: RwSignal<Lang>,
        loaded: Signal<Option<bool>>,
        calm: Signal<bool>,
        show: Callback<(String, Tone, &'static str)>,
    ) {
        Effect::new(move |_| {
            let Some(ready) = loaded.get() else { return };
            let l = lang.get();
            let data = me.with(|m| {
                let m = m.as_ref().filter(|_| ready)?;
                let reach = m.player.reach();
                let open = self.open.get().unwrap_or(reach);
                world.with(|w| Some((home_json(w.as_ref()?, m, l, open)?, open)))
            });
            // The curtain waits for the streets of a life that was found.
            fx::hold_map(!ready || (data.is_none() && me.with(Option::is_some)));
            if let Some((json, open)) = data {
                if self.open.get_untracked().is_none() {
                    self.open.set(Some(open));
                }
                fx::set_home(&json, open as u8);
            }
        });
        Effect::new(move |_| {
            if !calm.get() || self.playing.get() {
                return;
            }
            let Some(next) = self.news.with(|q| q.front().cloned()) else {
                return;
            };
            self.playing.set(true);
            self.news.update(|q| {
                q.pop_front();
            });
            let home = self.on.get_untracked();
            let l = lang.get_untracked();
            let (line, tone, who, after) = match next {
                News::Won(_) => (None, Tone::Good, "pops", 0),
                News::Lost(id, line) => {
                    if home {
                        fx::corner_news(&id, "lost");
                    } else if let Some(city) =
                        me.with_untracked(|m| m.as_ref().map(|m| m.player.city.clone()))
                    {
                        fx::pulse(&city, Tone::Bad);
                    }
                    (Some(line), Tone::Bad, "pops", if home { 900 } else { 300 })
                }
                News::Gone(who, line) => (Some(line), Tone::Bad, who, 100),
                News::Opened(reach) => {
                    fx::open_up(reach as u8);
                    self.open.set(Some(reach));
                    let line = reach.why().map(|t| l.pick(&t).to_string());
                    (line, Tone::Good, "pops", 1300)
                }
            };
            set_timeout(
                move || {
                    if let Some(line) = line {
                        show.run((line, tone, who));
                    }
                    self.playing.set(false);
                },
                Duration::from_millis(after),
            );
        });
    }
}

/// Closer, further, and home again: what two fingers do, for one thumb and for the keyboard.
#[component]
pub fn MapKeys(home: Home, lang: RwSignal<Lang>) -> impl IntoView {
    let end = move |by: i32| {
        home.view.with(|v| match by {
            1 => home.on.get() && v == "streets",
            _ => v == "world",
        })
    };
    view! {
        <div class="map-keys" role="group" aria-label=move || lang.get().of("Zoom", "Zoom")>
            <button type="button" disabled=move || end(-1) on:click=move |_| fx::zoom_map(-1)
                aria-label=move || lang.get().of("Further away", "Plus loin")>"−"</button>
            <button type="button" disabled=move || end(1) on:click=move |_| fx::zoom_map(1)
                aria-label=move || lang.get().of("Closer", "Plus près")>"+"</button>
        </div>
    }
}

/// The way back, whenever the map shows more than the streets.
#[component]
pub fn MyStreets(home: Home, lang: RwSignal<Lang>) -> impl IntoView {
    let away = Memo::new(move |_| home.view.with(|v| v != "streets"));
    view! {
        <Show when=move || away.get()>
            <button type="button" class="my-streets" on:click=move |_| fx::my_streets("streets")>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 11L12 3l9 8h-3v9h-4v-6h-4v6H6v-9z"/></svg>
                {move || lang.get().of("My streets", "Mes rues")}
            </button>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "homemap-test-1";

    fn kid() -> Player {
        let mut w = engine::starting_world(3).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Kid", "", &city).unwrap();
        let mut p = w.players[0].clone();
        p.situation = None;
        p
    }

    fn give(p: &mut Player, id: &str, h: Holder) {
        p.hood.iter_mut().find(|s| s.id == id).unwrap().holder = h;
    }

    #[test]
    fn a_lost_corner_is_told_in_the_words_of_the_ledger_or_in_plain_ones() {
        let mut was = kid();
        give(&mut was, "kim", Holder::You);
        let mut now = was.clone();
        give(&mut now, "kim", Holder::Rival);
        let told = changes(&was, &now, Lang::En, str::to_owned);
        assert_eq!(
            told,
            [News::Lost(
                "kim".into(),
                "You lost Kim's Grocery. Others stand there now.".into()
            )]
        );
        now.ledger.push(engine::Entry {
            tick: 1,
            text: engine::Text {
                en: "{rival} soldiers took Kim's Grocery.".into(),
                fr: "Coin perdu.".into(),
            },
            tone: Tone::Bad,
        });
        let told = changes(&was, &now, Lang::En, |s| s.replace("{rival}", "The Kings"));
        assert_eq!(
            told[0].line(),
            Some("The Kings soldiers took Kim's Grocery.")
        );
        assert!(changes(&now, &now, Lang::En, str::to_owned).is_empty());
        assert_eq!(
            changes(&now, &was, Lang::En, str::to_owned),
            [News::Won("kim".into())]
        );
    }

    #[test]
    fn whoever_leaves_the_crew_is_named_and_a_cell_is_not_leaving() {
        let mut was = kid();
        was.crew = vec![engine::CrewMember::new(
            "Nico Vega",
            engine::Trait::Loyal,
            60,
        )];
        let mut now = was.clone();
        let member = now.crew.remove(0);
        let told = changes(&was, &now, Lang::Fr, str::to_owned);
        assert_eq!(
            told[0].line(),
            Some("Nico Vega n'est plus dans ton équipe. Il te reste : 0.")
        );
        now.law.inside.push(engine::Inside { member, until: 9 });
        assert!(changes(&was, &now, Lang::Fr, str::to_owned).is_empty());
    }

    #[test]
    fn the_map_opens_once_when_the_name_travels() {
        let was = kid();
        let mut now = was.clone();
        now.life.stage = engine::Stage::Crew;
        assert_eq!(
            changes(&was, &now, Lang::En, str::to_owned),
            [News::Opened(Reach::City)]
        );
        for r in [Reach::City, Reach::Region, Reach::Country] {
            assert!(r.why().is_some());
        }
    }
}
