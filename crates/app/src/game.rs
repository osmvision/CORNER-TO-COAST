use std::collections::VecDeque;

use engine::{
    Act, Difficulty, Entry, Event, EventKind, Gender, News, PORTRAITS, Recap, ThreatKind, Tone,
    WorldEvent,
};
use leptos::{prelude::*, task::spawn_local};

use crate::act;
use crate::almost::AlmostBar;
use crate::auth::{Account, SignIn, SignOut};
use crate::backroom::{BackRoom, RoomRow};
use crate::calendar::{CalendarSheet, DateBlock, Passing, WeekChange};
use crate::cast;
use crate::crew;
use crate::cutin::{Callout, Intro, LangPick, SituationStage};
use crate::empire::{self, CityList, EmpireBar};
use crate::gang::Naming;
use crate::homemap::{self, Home, MapKeys, MyStreets};
use crate::hood::CornerSheet;
use crate::i18n::{self, Key, Lang, t};
use crate::inspect::PlaceInspector;
use crate::life::{LifeCards, LifePanel, Move, RetireButton, TimeBar};
use crate::lives::LivesMenu;
use crate::map3d::{self, Hover, Map3D, MapMode, fx};
use crate::modes::MapModes;
use crate::nemesis::WantedPoster;
use crate::paper::Paper;
use crate::place::PlaceScene;
use crate::play;
use crate::powers;
use crate::resbar::ResourceBar;
use crate::rise::{Celebration, JobsPanel, RecapCard};
use crate::runs::{self, Desk, RunLine, RunOrder, Runs};
use crate::sound::{self, SoundControl};
use crate::street::{self, DiveBar, SpotScene};
use crate::{
    Arrival, JoinForm, Lives, Logo, PlayerView, WorldView, answer_case, arrive, decide,
    empire_order, end_week, fast_forward, get_world, hustle, join_game, list_lives, meet_heir,
    move_on_rival, name_gang, open_scene, pick_power, play_act, play_open, promotion, recap,
    retire, spend_money, take_corner,
};

/// Fills {city}, {power}, {boss} and {rival} from the player's city.
fn fill(text: &str, lang: Lang, w: Option<&WorldView>, city: &str) -> String {
    let Some(w) = w else { return text.to_string() };
    let Some(c) = w.city(city) else {
        return text.to_string();
    };
    let (power, boss) = w
        .gang(city)
        .map(|p| (lang.pick(&p.name).to_string(), p.boss.clone()))
        .unwrap_or_default();
    let rival = map3d::rivals(w, city).first().map_or_else(
        || lang.of("a rival crew", "une bande rivale").to_string(),
        |p| lang.pick(&p.name).to_string(),
    );
    lang.contract(
        text.replace("{city}", &c.name)
            .replace("{power}", &power)
            .replace("{boss}", &boss)
            .replace("{rival}", &rival),
    )
}

fn tone_class(tone: Tone) -> &'static str {
    match tone {
        Tone::Good => "good",
        Tone::Bad => "bad",
        Tone::Plain => "plain",
    }
}

#[cfg(feature = "hydrate")]
mod browser {
    use crate::i18n::Lang;

    const KEY: &str = "ctc_player";

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn player_id() -> Option<String> {
        storage()?.get_item(KEY).ok()?
    }

    pub fn saved_lang() -> Option<Lang> {
        match storage()?.get_item("ctc_lang").ok()??.as_str() {
            "fr" => Some(Lang::Fr),
            "en" => Some(Lang::En),
            _ => None,
        }
    }

    pub fn save_lang(lang: Lang) {
        if let Some(s) = storage() {
            let _ = s.set_item("ctc_lang", if lang == Lang::Fr { "fr" } else { "en" });
        }
    }

    pub fn browser_lang() -> Lang {
        let fr = web_sys::window()
            .and_then(|w| w.navigator().language())
            .is_some_and(|l| l.to_lowercase().starts_with("fr"));
        if fr { Lang::Fr } else { Lang::En }
    }

    pub fn news_seen() -> Option<u64> {
        storage()?.get_item("ctc_news").ok()??.parse().ok()
    }

    pub fn set_news_seen(tick: u64) {
        if let Some(s) = storage() {
            let _ = s.set_item("ctc_news", &tick.to_string());
        }
    }

    pub fn saved_mode() -> Option<String> {
        storage()?.get_item("ctc_mode").ok()?
    }

    pub fn save_mode(mode: &str) {
        if let Some(s) = storage() {
            let _ = s.set_item("ctc_mode", mode);
        }
    }

    pub fn new_player_id() -> String {
        let id = web_sys::window()
            .and_then(|w| w.crypto().ok())
            .map(|c| c.random_uuid())
            .unwrap_or_else(|| format!("p-{}", (js_sys::Math::random() * 1e16) as u64));
        if let Some(s) = storage() {
            let _ = s.set_item(KEY, &id);
        }
        id
    }
}

fn stored_player_id() -> Option<String> {
    #[cfg(feature = "hydrate")]
    return browser::player_id();
    #[cfg(not(feature = "hydrate"))]
    None
}

fn new_player_id() -> String {
    #[cfg(feature = "hydrate")]
    return browser::new_player_id();
    #[cfg(not(feature = "hydrate"))]
    String::new()
}

fn saved_lang() -> Option<Lang> {
    #[cfg(feature = "hydrate")]
    return browser::saved_lang();
    #[cfg(not(feature = "hydrate"))]
    None
}

fn save_lang(lang: Lang) {
    #[cfg(feature = "hydrate")]
    browser::save_lang(lang);
    #[cfg(not(feature = "hydrate"))]
    let _ = lang;
}

fn browser_lang() -> Lang {
    #[cfg(feature = "hydrate")]
    return browser::browser_lang();
    #[cfg(not(feature = "hydrate"))]
    Lang::En
}

fn news_seen() -> Option<u64> {
    #[cfg(feature = "hydrate")]
    return browser::news_seen();
    #[cfg(not(feature = "hydrate"))]
    None
}

fn set_news_seen(tick: u64) {
    #[cfg(feature = "hydrate")]
    browser::set_news_seen(tick);
    #[cfg(not(feature = "hydrate"))]
    let _ = tick;
}

fn saved_mode() -> MapMode {
    #[cfg(feature = "hydrate")]
    let saved = browser::saved_mode();
    #[cfg(not(feature = "hydrate"))]
    let saved: Option<String> = None;
    saved.and_then(|m| MapMode::parse(&m)).unwrap_or_default()
}

fn save_mode(mode: MapMode) {
    #[cfg(feature = "hydrate")]
    browser::save_mode(mode.id());
    #[cfg(not(feature = "hydrate"))]
    let _ = mode;
}

const PRESS_MAX: usize = 5;
const PRESS_STEP: std::time::Duration = std::time::Duration::from_millis(3800);

/// How long a message stays up: long enough to read it at an easy pace.
fn read_time(text: &str) -> u64 {
    (2500 + text.chars().count() as u64 * 60).clamp(4500, 12000)
}

type Toast = (u64, String, Tone, &'static str);

#[component]
pub fn GameScreen() -> impl IntoView {
    let lang = RwSignal::new(Lang::En);
    let lang_chosen = RwSignal::new(false);
    Effect::new(move |_| {
        if let Some(l) = saved_lang() {
            lang.set(l);
            lang_chosen.set(true);
        }
    });
    Effect::new(move |prev: Option<()>| {
        let l = lang.get();
        if let Some(html) = document().document_element() {
            let _ = html.set_attribute("lang", l.of("en", "fr"));
        }
        if prev.is_some() {
            save_lang(l);
        }
    });
    let pid = RwSignal::new(None::<String>);
    // Bumped when the world moved (a week ended): the map and the player are read again.
    let ticks = RwSignal::new(0u64);
    let world_res = Resource::new(
        move || ticks.get(),
        move |_| get_world(pid.get_untracked().unwrap_or_default()),
    );
    let world = Signal::derive(move || world_res.get().and_then(Result::ok));
    // The life of whoever the cookie names travels inside the page: nothing to ask for on the way in.
    let arrival = Resource::new(|| (), |()| arrive(String::new()));
    let press = RwSignal::new(None::<(usize, Vec<WorldEvent>)>);
    // The changes since the last visit, kept so the player can look at the map as it was.
    let recent = RwSignal::new(Vec::<WorldEvent>::new());
    let before = RwSignal::new(false);
    let shown = Signal::derive(move || {
        let w = world.get()?;
        Some(press.with(|p| match p {
            Some((i, evs)) => w.rewound(&evs[(*i).min(evs.len())..]),
            None if before.get() => recent.with(|r| w.rewound(r)),
            None => w,
        }))
    });
    let has_before = Signal::derive(move || {
        press.with(Option::is_none)
            && recent.with(|r| r.iter().any(|e| matches!(e.news, News::Takeover { .. })))
    });
    let animate = Signal::derive(move || press.with(|p| !matches!(p, Some((0, _)))));
    let press_timer = StoredValue::new(None::<IntervalHandle>);
    let world_now = StoredValue::new(None::<WorldView>);
    Effect::new(move |_| world_now.set_value(world.get()));
    let me = RwSignal::new(None::<PlayerView>);
    let joined = Memo::new(move |_| me.with(Option::is_some));
    let situation = Memo::new(move |_| me.with(|m| m.as_ref().and_then(|m| m.situation.clone())));
    let lives = RwSignal::new(None::<Lives>);
    let show_lives = RwSignal::new(false);
    let wall = crate::wall::WallDesk::new(pid);
    provide_context(wall);
    let ready = RwSignal::new(false);
    // The life could not be read: say so, rather than offer to start a new one.
    let unread = RwSignal::new(false);
    let auth = RwSignal::new(Account::default());
    let intro_done = RwSignal::new(false);
    let paper = RwSignal::new(false);
    let join_city = RwSignal::new(None::<String>);
    let hover = RwSignal::new(None::<Hover>);
    let mounted = RwSignal::new(false);
    let dive = RwSignal::new(None::<String>);
    let place = RwSignal::new(None::<String>);
    let home = Home::new();
    // Inside a city, other than on the player's own streets.
    let away_in = Memo::new(move |_| dive.with(Option::is_some) && !home.on.get());
    let desk = Desk(RwSignal::new(None));
    provide_context(desk);
    let sheet = RwSignal::new(None::<String>);
    let mode = RwSignal::new(MapMode::default());
    let inspect = RwSignal::new(None::<(String, String)>);
    let in_world = RwSignal::new(false);
    let country = RwSignal::new(None::<(String, String)>);
    let toast = RwSignal::new(None::<Toast>);
    // A turn just ended: a new scene says enough by itself, so small talk stays in the Ledger.
    let turned = StoredValue::new(false);
    // Headlines printed since the paper was last opened: a red dot on the menu.
    let unread_news = RwSignal::new(false);
    let menu = RwSignal::new(false);
    let calendar = RwSignal::new(false);
    let naming = RwSignal::new(false);
    let toasts = StoredValue::new(0u64);
    let voice = StoredValue::new("pops");
    let last_seq = StoredValue::new(None::<u64>);
    let asked = StoredValue::new(powers::Asked::None);
    let picking = RwSignal::new(false);
    let celebrations = RwSignal::new(VecDeque::<Event>::new());
    // An old choice coming back, a job done: each has its moment before the next scene.
    let celebrating = Memo::new(move |_| celebrations.with(|q| !q.is_empty()));
    let speaking = Memo::new(move |_| toast.with(Option::is_some));
    let away = RwSignal::new(None::<Recap>);
    let year = RwSignal::new(None::<engine::YearReport>);
    let printed = Memo::new(move |_| year.with(Option::is_some));
    let show_end = RwSignal::new(false);
    let busy = RwSignal::new(false);
    // Weeks gone by, shown before their news.
    let passing = RwSignal::new(None::<Passing>);
    // On a phone the player's file is a strip that opens into the full dossier. On a wide
    // screen the file is always open, and this opens the second column.
    let dossier = RwSignal::new(false);
    let room = RwSignal::new(false);

    let my_city = move || me.with_untracked(|m| m.as_ref().map(|m| m.player.city.clone()));
    let fill_here = Callback::new(move |text: String| {
        let lang = lang.get();
        let city = my_city()
            .or_else(|| join_city.get_untracked())
            .unwrap_or_default();
        let g = me.with_untracked(|m| m.as_ref().map(|m| m.player.identity.gender));
        let text = engine::gendered(&text, g.unwrap_or_default());
        world.with(|w| fill(&text, lang, w.as_ref(), &city))
    });

    let show = move |text: String, tone: Tone, who: &'static str| {
        let n = toasts.get_value() + 1;
        toasts.set_value(n);
        let life = read_time(&text);
        toast.set(Some((n, text, tone, who)));
        set_timeout(
            move || {
                if toast.get_untracked().is_some_and(|(k, ..)| k == n) {
                    toast.set(None);
                }
            },
            std::time::Duration::from_millis(life),
        );
    };
    let fail = move |e: ServerFnError| {
        show(
            i18n::error(lang.get_untracked(), &e.to_string()).to_string(),
            Tone::Bad,
            "pops",
        )
    };

    // A fresh view of the player: announce whatever the Ledger gained since the last one.
    let apply = move |v: PlayerView| {
        let changed = me.with_untracked(|m| {
            m.as_ref()
                .is_some_and(|m| m.player.ledger != v.player.ledger)
        });
        let city = v.player.city.clone();
        let turn = turned.get_value();
        turned.set_value(false);
        let hushed = |tone: Tone| turn && v.situation.is_some() && tone != Tone::Bad;
        let l = lang.get_untracked();
        let street = me.with_untracked(|m| {
            let was = &m.as_ref()?.player;
            Some(homemap::changes(was, &v.player, l, |s| {
                world_now.with_value(|w| fill(s, l, w.as_ref(), &city))
            }))
        });
        let street = street.unwrap_or_default();
        if let Some(last) = v.player.ledger.last().filter(|_| changed) {
            let lang = lang.get_untracked();
            let text =
                world_now.with_value(|w| fill(lang.pick(&last.text), lang, w.as_ref(), &city));
            // A loss is told while the map shows it.
            if !hushed(last.tone) && !street.iter().any(|n| n.line() == Some(&*text)) {
                show(text, last.tone, voice.get_value());
            }
            fx::pulse(&city, last.tone);
        }
        voice.set_value("pops");
        let seen = last_seq.get_value().unwrap_or(v.player.event_seq);
        let mut fresh: Vec<Event> = v
            .player
            .events
            .iter()
            .filter(|e| e.seq > seen)
            .cloned()
            .collect();
        // A year skipped can bring back many old choices: show the last two, the Ledger has them all.
        let mut spare = fresh
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Echo { .. }))
            .count()
            .saturating_sub(2);
        fresh.retain(|e| {
            let skip = spare > 0 && matches!(e.kind, EventKind::Echo { .. });
            spare -= usize::from(skip);
            !skip
        });
        // A power that waits is offered after the player's next move, never as the page opens.
        if last_seq.with_value(Option::is_some) {
            let mut seen = asked.get_value();
            fresh.extend(powers::come_due(&v, &fresh, &mut seen));
            asked.set_value(seen);
        }
        if !fresh.is_empty() {
            celebrations.update(|q| q.extend(fresh));
        }
        last_seq.set_value(Some(v.player.event_seq));
        // A year printed since the last look: the special edition.
        let read = me.with_untracked(|m| {
            m.as_ref()
                .map(|m| m.player.life.years.last().map_or(0, |y| y.tick))
        });
        if let (Some(read), Some(y)) = (read, v.player.life.years.last())
            && y.tick > read
        {
            year.set(Some(y.clone()));
        }
        me.with_untracked(|m| {
            if let Some(m) = m {
                sound::fx::gains(&m.player, &v.player, lang.get_untracked());
            }
        });
        me.set(Some(v));
        home.tell(street);
    };

    Effect::new(move |_| {
        spawn_local(async move {
            let mut id = stored_player_id();
            let ask = async |id: String| {
                arrive(id).await.unwrap_or(Arrival {
                    unread: true,
                    ..Default::default()
                })
            };
            let mut found = match arrival.await {
                Ok(a) => a,
                Err(_) => ask(id.clone().unwrap_or_default()).await,
            };
            if found.status.known() {
                id = Some(id.unwrap_or_else(new_player_id));
            }
            // Without accounts, or with a life begun before them, only this browser knows the id.
            let asked = found.me.is_none() && id.is_some();
            if let Some(id) = id.clone().filter(|_| asked) {
                found = ask(id).await;
            }
            let status = found.status;
            // A guest sent back from Google or Discord never sees the sign-in panel that says why.
            if status.guest
                && let Some(why) = crate::auth::sign_in_trouble()
            {
                show(t(lang.get_untracked(), why).into(), Tone::Bad, "pops");
            }
            auth.set(status);
            pid.set(id.clone());
            if id.is_some() {
                let kept = found.kept;
                let playing = found.me.is_some();
                if let Some(v) = found.me {
                    last_seq.set_value(Some(v.player.event_seq));
                    me.set(Some(v));
                } else if found.unread {
                    unread.set(true);
                }
                // Lives kept but none in play: let the player choose which one to go back to.
                let fresh = crate::lives::take_fresh();
                // Somebody on another life has read the first paper already.
                if fresh {
                    intro_done.set(true);
                }
                if !playing
                    && !unread.get_untracked()
                    && !fresh
                    && kept.as_ref().is_some_and(|k| !k.lives.is_empty())
                {
                    show_lives.set(true);
                }
                lives.set(kept);
            }
            // The page came with the America of whoever the cookie names, or an untouched one.
            if asked {
                world_res.refetch();
            }
            ready.set(true);
            let Some(id) = id.filter(|_| me.with_untracked(Option::is_some)) else {
                return;
            };
            if let Ok(r) = recap(id.clone()).await
                && !r.is_quiet()
            {
                away.set(Some(r));
            }
            // Lives begun in this browser before accounts may still have to join the others.
            if !asked && let Ok(kept) = list_lives(id).await {
                lives.set(Some(kept));
            }
        });
    });

    // The world around America speaks the player's language.
    Effect::new(move |_| {
        if mounted.get() {
            fx::set_world(&map3d::world_json(lang.get()));
        }
    });

    Effect::new(move |_| {
        if !mounted.get() {
            return;
        }
        let label = lang.get().of("YOU", "TOI");
        match me.with(|m| {
            m.as_ref().map(|m| {
                let p = &m.player;
                (
                    p.city.clone(),
                    p.crew.len() as u32 + 1,
                    p.identity.portrait.clone(),
                    p.gang.as_ref().map_or(String::new(), |g| g.color.clone()),
                )
            })
        }) {
            Some((city, crew, face, color)) => {
                fx::set_player(&city, crew, label, &face, &color);
            }
            None => {
                if let Some(c) = join_city.get() {
                    fx::fly_to_city(&c);
                }
            }
        }
    });

    let on_pick = Callback::new(move |(kind, id): (String, String)| match kind.as_str() {
        "city" if me.with_untracked(Option::is_none) => join_city.set(Some(id)),
        "city" | "state" => inspect.set(Some((kind, id))),
        "enter" if my_city().as_ref() == Some(&id) => {
            dossier.set(false);
            hover.set(None);
            fx::my_streets("city");
        }
        "enter" => {
            dossier.set(false);
            let l = lang.get_untracked();
            let json = world_now.with_value(|w| {
                w.as_ref().and_then(|w| {
                    let places = me.with_untracked(|m| street::places(w, m.as_ref(), &id, l));
                    map3d::dive_json(w, &id, l, 0, places)
                })
            });
            if let Some(json) = json {
                hover.set(None);
                fx::enter_city(&json);
            }
        }
        "home" => {
            home.on.set(!id.is_empty());
            place.set(None);
            dive.set((!id.is_empty()).then_some(id));
        }
        "view" => home.view.set(id),
        "dive" => {
            place.set(None);
            dive.set((!id.is_empty()).then_some(id));
        }
        "place" => place.set(Some(id)),
        "corner" => sheet.set(Some(id)),
        // The camera crossed into (or out of) world scale: one map, no change of scene.
        "world" => in_world.set(id == "on"),
        // "ID|Name" from the atlas, or "" for the sea.
        "country" => match id.split_once('|') {
            Some(("USA", _)) => fx::leave_world(),
            Some((code, name)) => {
                fx::select_country(code);
                country.set(Some((code.to_string(), name.to_string())));
            }
            None => {
                fx::select_country("");
                country.set(None);
            }
        },
        _ => {}
    });

    Effect::new(move |_| {
        if mounted.get() {
            fx::set_enter_label(t(lang.get(), Key::EnterCity));
        }
    });
    let on_enter = Callback::new(move |id: String| on_pick.run(("enter".into(), id)));
    let weekly = Signal::derive(move || {
        let since = away.with(|r| r.as_ref().map(|r| r.since));
        let closed = me.with(|m| {
            m.as_ref()
                .and_then(|m| m.player.weeks.last().map(|w| w.tick))
        });
        since.zip(closed).is_some_and(|(since, t)| t > since)
    });

    // In another city, the gang's places follow the game too.
    Effect::new(move |_| {
        let Some(city) = dive.get().filter(|_| !home.on.get()) else {
            return;
        };
        let l = lang.get();
        let json = world
            .with(|w| me.with(|m| Some(street::places_json(w.as_ref()?, m.as_ref(), &city, l))));
        if let Some(json) = json {
            fx::set_places(&json);
        }
    });

    // The map mode is remembered on this device; restored once the page is live, so the server
    // render and the first client render agree.
    Effect::new(move |first: Option<()>| {
        let now = mode.get();
        if first.is_none() {
            let saved = saved_mode();
            if saved != now {
                mode.set(saved);
            }
        } else {
            save_mode(now);
        }
    });
    Effect::new(move |_| {
        if !mounted.get() {
            return;
        }
        let m = mode.get();
        let json = world.with(|w| {
            me.with(|p| {
                w.as_ref()
                    .map(|w| map3d::mode_json(w, p.as_ref().map(|p| &p.player), lang.get()))
            })
        });
        // Runs after every world update so the overlays follow new heat and new moves.
        let _ = shown.get();
        if let Some(json) = json {
            fx::set_mode(m, &json);
        }
    });

    // The music follows the player: the table, a city's streets, the world, or trouble at the door.
    let trouble = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref().is_some_and(|m| {
                m.player.heat >= 75 || crate::law::judge(Lang::En, &m.player).is_some()
            })
        })
    });
    Effect::new(move |_| {
        sound::fx::set_scene(if trouble.get() {
            "tension"
        } else if in_world.get() {
            "world"
        } else if away_in.get() {
            "street"
        } else {
            "table"
        });
    });
    // Under the music, the place: the street in a city, the store, the precinct, the laundromat.
    Effect::new(move |_| {
        let here = place.get();
        sound::fx::set_place(match (away_in.get(), here.as_deref()) {
            (_, Some("store")) => "store",
            (_, Some("precinct")) => "precinct",
            (_, Some("suds")) => "suds",
            (true, _) => "street",
            (false, _) => "",
        });
    });
    Effect::new(move |_| {
        if let Some(era) = world.with(|w| w.as_ref().map(|w| w.era)) {
            sound::fx::set_era(era);
        }
    });
    // A new scene to answer earns a soft cue; the scene itself is always on screen.
    Effect::new(move |was: Option<Option<String>>| {
        let now = situation.with(|s| s.as_ref().map(|s| s.id.clone()));
        if now.is_some() && was.is_some_and(|w| w != now) {
            sound::fx::cue("story");
        }
        now
    });

    // A message belongs to the view it was said in.
    Effect::new(move |was: Option<(bool, bool, bool)>| {
        let now = (
            dive.with(Option::is_some),
            place.with(Option::is_some),
            paper.get(),
        );
        if was.is_some_and(|w| w != now) {
            toast.set(None);
        }
        now
    });

    let _keys = window_event_listener(leptos::ev::keydown, move |e| {
        if e.key() != "Escape" {
            return;
        }
        if room.get_untracked() {
            room.set(false);
        } else if menu.get_untracked() {
            menu.set(false);
        } else if wall.close() {
            // It hangs over everything else.
        } else if calendar.get_untracked() {
            calendar.set(false);
        } else if show_lives.get_untracked() {
            show_lives.set(false);
        } else if paper.get_untracked() {
            paper.set(false);
        } else if dossier.get_untracked() {
            dossier.set(false);
        } else if sheet.get_untracked().is_some() {
            sheet.set(None);
        } else if inspect.get_untracked().is_some() {
            inspect.set(None);
        } else if country.get_untracked().is_some() {
            fx::select_country("");
            country.set(None);
        } else if desk.0.get_untracked().is_some() {
            desk.0.set(None);
        } else if place.get_untracked().is_some() {
            place.set(None);
        } else if away_in.get_untracked() {
            fx::leave_city();
        }
    });

    let on_join = Callback::new(move |mut form: JoinForm| {
        let Some(city) = join_city.get_untracked() else {
            show(
                t(lang.get_untracked(), Key::ErrCity).into(),
                Tone::Bad,
                "pops",
            );
            return;
        };
        let id = pid.get_untracked().unwrap_or_else(new_player_id);
        pid.set(Some(id.clone()));
        form.city = city;
        spawn_local(async move {
            match join_game(id.clone(), form).await {
                Ok(v) => {
                    last_seq.set_value(Some(v.player.event_seq));
                    me.set(Some(v));
                }
                Err(e) => fail(e),
            }
        });
    });

    // The scene of an energy action: it opens on the tap, and closes on what came back.
    let act_start = move |act: Act, corner: Option<(&str, engine::Approach)>| {
        me.with_untracked(|m| {
            if let Some(m) = m {
                act::start(act, corner, &m.player, lang.get_untracked());
            }
        });
    };
    let act_end = move |act: Act, answer: Option<&PlayerView>| {
        me.with_untracked(|m| {
            let players = m.as_ref().zip(answer).map(|(m, v)| (&m.player, &v.player));
            act::end(act, players, lang.get_untracked());
        });
    };

    // An action is played, or runs on Auto: the player's choice, remembered on the device.
    let auto = RwSignal::new(false);
    // Who goes on a hit, picked behind the door of a gang's place.
    let team = crew::Pick::new();
    on_cleanup(play::close);
    // Plays the action's game. `true` when that settled it, `false` when Auto has to do it: the
    // player asked for it, there is nothing to play, or the game could not be shown.
    let play_game = move |id: String, act: Act, corner: Option<(String, engine::Approach)>| async move {
        if auto.get_untracked() {
            return false;
        }
        let (place, how) = corner
            .clone()
            .unwrap_or((String::new(), engine::Approach::Force));
        play::warm(act, &place, how);
        let (name, how_name) = (format!("{act:?}"), format!("{how:?}"));
        let who = team.sent();
        let dealt = play_open(
            id.clone(),
            name.clone(),
            place.clone(),
            how_name.clone(),
            who.clone(),
        )
        .await;
        let opening = match dealt {
            Ok(Some(o)) => o,
            Ok(None) => return false,
            Err(e) => {
                busy.set(false);
                fail(e);
                return true;
            }
        };
        let lang_now = lang.get_untracked();
        let options = me.with_untracked(|m| {
            m.as_ref().map(|m| {
                world_now.with_value(|w| {
                    let names = |s: &str| fill(s, lang_now, w.as_ref(), &m.player.city);
                    play::options(&opening, act, &m.player, w.as_ref(), lang_now, names)
                })
            })
        });
        let Some(options) = options else { return false };
        let result = match play::open(options).await {
            play::End::Auto => return false,
            play::End::Closed => {
                busy.set(false);
                return true;
            }
            play::End::Played(result) => result,
        };
        let answer = play_act(id, name, place.clone(), how_name, who, result).await;
        busy.set(false);
        match answer {
            Ok(v) => {
                // After a break-in or a stakeout the Ledger's line says it all.
                let quiet =
                    engine::parse_case(&place).is_some() || engine::parse_watch(&place).is_some();
                me.with_untracked(|m| {
                    if let Some(m) = m.as_ref().filter(|_| !quiet) {
                        let corner = corner.as_ref().map(|(id, how)| (id.as_str(), *how));
                        act::result(act, corner, &m.player, &v.player, lang_now);
                    }
                });
                apply(v);
            }
            Err(e) => fail(e),
        }
        true
    };

    let on_act = Callback::new(move |act: Act| {
        if act == Act::TakeCorner {
            sheet.set(Some(String::new()));
            return;
        }
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        let crew = me.with_untracked(|m| m.as_ref().and_then(|m| cast::crew_face(&m.player.crew)));
        voice.set_value(match act {
            Act::Dice => "you",
            Act::Collect | Act::TakeCorner => crew.unwrap_or("you"),
            Act::Recruit | Act::LayLow => "pops",
        });
        spawn_local(async move {
            if play_game(id.clone(), act, None).await {
                return;
            }
            act_start(act, None);
            let answer = hustle(id, format!("{act:?}")).await;
            busy.set(false);
            act_end(act, answer.as_ref().ok());
            match answer {
                Ok(v) => apply(v),
                Err(e) => fail(e),
            }
        });
    });

    let on_take = Callback::new(move |(corner, approach): (String, engine::Approach)| {
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        let crew = me.with_untracked(|m| m.as_ref().and_then(|m| cast::crew_face(&m.player.crew)));
        voice.set_value(match approach {
            engine::Approach::Force => crew.unwrap_or("you"),
            _ => "you",
        });
        spawn_local(async move {
            let target = Some((corner.clone(), approach));
            if play_game(id.clone(), Act::TakeCorner, target).await {
                return;
            }
            act_start(Act::TakeCorner, Some((&corner, approach)));
            let answer = take_corner(id, corner, format!("{approach:?}"), team.sent()).await;
            busy.set(false);
            act_end(Act::TakeCorner, answer.as_ref().ok());
            match answer {
                Ok(v) => apply(v),
                Err(e) => fail(e),
            }
        });
    });

    let on_spend = Callback::new(move |(what, corner): (engine::Spend, String)| {
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        voice.set_value(match what {
            engine::Spend::Lawyer | engine::Spend::Bail => "brody",
            engine::Spend::Doctor => "pops",
            _ => "you",
        });
        spawn_local(async move {
            // Asking around is played: the player goes and looks.
            let watch = (format!("watch#{corner}"), engine::Approach::Force);
            if what == engine::Spend::Scout
                && play_game(id.clone(), Act::TakeCorner, Some(watch)).await
            {
                return;
            }
            let answer = spend_money(id, format!("{what:?}"), corner).await;
            busy.set(false);
            match answer {
                Ok(v) => apply(v),
                Err(e) => fail(e),
            }
        });
    });

    let on_case = Callback::new(move |(card, answer, who): crate::law::Reply| {
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        voice.set_value("you");
        spawn_local(async move {
            // A break-in is played: the hiding game, in the precinct.
            let target = Some((format!("case#{card}"), engine::Approach::Force));
            if answer == engine::Answer::Steal && play_game(id.clone(), Act::LayLow, target).await {
                return;
            }
            let answer = answer_case(id, card, format!("{answer:?}"), who).await;
            busy.set(false);
            match answer {
                Ok(v) => apply(v),
                Err(e) => fail(e),
            }
        });
    });

    let on_rival = Callback::new(move |what: engine::FoeMove| {
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        voice.set_value("you");
        spawn_local(async move {
            let answer = move_on_rival(id, format!("{what:?}")).await;
            busy.set(false);
            match answer {
                Ok(v) => apply(v),
                Err(e) => fail(e),
            }
        });
    });

    let on_order = Callback::new(move |order: engine::Order| {
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        voice.set_value("you");
        // A war is planned on the sheet and followed on the map; the rest stays on the sheet.
        let leave = matches!(order, engine::Order::War { .. } | engine::Order::PullBack);
        spawn_local(async move {
            let order = serde_json::to_string(&order).unwrap_or_default();
            let answer = empire_order(id, order).await;
            busy.set(false);
            match answer {
                Ok(v) => {
                    if leave {
                        inspect.set(None);
                    }
                    apply(v);
                    ticks.update(|t| *t += 1);
                }
                Err(e) => fail(e),
            }
        });
    });
    let on_run = Callback::new(move |what: RunOrder| {
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        voice.set_value("you");
        spawn_local(async move {
            let answer = runs::order(id, what).await;
            busy.set(false);
            match answer {
                Ok(v) => apply(v),
                Err(e) => fail(e),
            }
        });
    });
    let run_waits = Signal::derive(move || {
        celebrating.get() || printed.get() || paper.get() || away.with(Option::is_some)
    });
    let empire_line = Memo::new(move |_| {
        let l = lang.get();
        world.with(|w| {
            me.with(|m| {
                w.as_ref()
                    .zip(m.as_ref())
                    .and_then(|(w, m)| empire::line(l, w, m))
            })
        })
    });

    // From a date in the calendar to the place where something can be done about it.
    let on_go = Callback::new(move |go: engine::Go| match go {
        engine::Go::Nowhere => {}
        engine::Go::City(id) => {
            fx::fly_to_city(&id);
            inspect.set(Some(("city".into(), id)));
        }
        engine::Go::Street => {
            fx::my_streets("streets");
        }
        engine::Go::Corner(id) => sheet.set(Some(id)),
        engine::Go::Crew => dossier.set(true),
    });

    let calm = Signal::derive(move || {
        !(run_waits.get()
            || speaking.get()
            || menu.get()
            || calendar.get()
            || naming.get()
            || room.get()
            || wall.is_open()
            || sheet.with(Option::is_some)
            || place.with(Option::is_some)
            || passing.with(Option::is_some))
    });
    let telling = Memo::new(move |_| home.telling(calm.get()));
    home.run(
        me,
        world,
        lang,
        Signal::derive(move || mounted.get().then(|| ready.get())),
        calm,
        Callback::new(move |(text, tone)| show(text, tone, "pops")),
    );

    // Everything that moves the life on: a turn, a skip, a promotion, an heir, retirement.
    let on_move = Callback::new(move |what: Move| {
        let Some(id) = pid.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        voice.set_value("you");
        spawn_local(async move {
            let skipping = what == Move::Skip;
            let answer = match what {
                Move::Turn => end_week(id).await,
                Move::Skip => fast_forward(id).await,
                Move::Promote => promotion(id, true).await,
                Move::Stay => promotion(id, false).await,
                Move::Retire => retire(id).await,
                Move::Heir(gender, portrait) => meet_heir(id, gender, portrait).await,
            };
            match answer {
                Ok(v) => {
                    let skip = (v.player.life.skip.clone()).filter(|s| skipping && s.turns > 0);
                    let (line, now) = (skip.clone(), v.clone());
                    let then = Callback::new(move |()| {
                        busy.set(false);
                        turned.set_value(true);
                        apply(v.clone());
                        if let Some(s) = &line {
                            show(i18n::skipped(lang.get_untracked(), s), Tone::Plain, "you");
                        }
                        ticks.update(|t| *t += 1);
                    });
                    let show = me.with_untracked(|m| {
                        let was = m.as_ref().filter(|_| !crate::cutin::reduced_motion())?;
                        Passing::between(was, &now, skip, then)
                    });
                    match show {
                        Some(p) => passing.set(Some(p)),
                        None => then.run(()),
                    }
                }
                Err(e) => {
                    busy.set(false);
                    fail(e)
                }
            }
        });
    });

    // A choice is made once: the second of two quick taps would answer a card that is already gone.
    let answering = StoredValue::new(false);
    let on_choose = Callback::new(move |(situation, choice): (String, usize)| {
        let Some(id) = pid.get_untracked() else {
            return;
        };
        let asked =
            me.with_untracked(|m| m.as_ref()?.situation.as_ref().map(|s| s.id == situation));
        if answering.get_value() || asked != Some(true) {
            return;
        }
        answering.set_value(true);
        let who = me
            .with_untracked(|m| {
                m.as_ref()
                    .and_then(|m| m.situation.as_ref()?.speaker.clone())
            })
            .and_then(|s| cast::find(&s))
            .map_or("pops", |m| m.id);
        voice.set_value(who);
        // Some choices are played by hand, unless the player leaves the games to Auto.
        let scene = me.with_untracked(|m| {
            (m.as_ref()?.situation.as_ref()?.choices.get(choice)?.play)
                .filter(|_| !auto.get_untracked())
        });
        spawn_local(async move {
            let mut result = None;
            if let Some(scene) = scene {
                let (act, how) = play::borrowed(scene);
                play::warm(act, "", how);
                let dealt = match open_scene(id.clone(), situation.clone(), choice).await {
                    Ok(o) => o,
                    Err(e) => {
                        answering.set_value(false);
                        return fail(e);
                    }
                };
                let l = lang.get_untracked();
                let options = me.with_untracked(|m| {
                    let (m, o) = (m.as_ref()?, dealt.as_ref()?);
                    let card = m.situation.as_ref()?;
                    world_now.with_value(|w| {
                        let names = |s: &str| fill(s, l, w.as_ref(), &m.player.city);
                        Some(play::scene_options(
                            o,
                            scene,
                            card,
                            &m.player,
                            w.as_ref(),
                            l,
                            names,
                        ))
                    })
                });
                if let Some(options) = options {
                    match play::open(options).await {
                        // Back to the card, to choose again.
                        play::End::Closed => return answering.set_value(false),
                        play::End::Auto => {}
                        play::End::Played(r) => result = Some(r),
                    }
                }
            }
            let answer = decide(id, situation, choice, result).await;
            answering.set_value(false);
            match answer {
                Ok(v) => apply(v),
                Err(e) => fail(e),
            }
        });
    });

    // The gang's name: the opening asks for it with a card, an older life from its file.
    let on_gang = Callback::new(move |(name, color): (String, String)| {
        let Some(id) = pid.get_untracked() else {
            return;
        };
        let card = me.with_untracked(|m| {
            (m.as_ref().and_then(|m| m.situation.as_ref()))
                .is_some_and(|s| s.id == engine::GANG_CARD)
        });
        voice.set_value("pops");
        spawn_local(async move {
            match name_gang(id, name, color, card).await {
                Ok(v) => {
                    naming.set(false);
                    apply(v);
                }
                Err(e) => fail(e),
            }
        });
    });

    let on_power = Callback::new(move |power: String| {
        let Some(id) = pid.get_untracked() else {
            return;
        };
        picking.set(true);
        spawn_local(async move {
            match pick_power(id, power).await {
                Ok(v) => {
                    apply(v);
                    // The card itself says what was picked.
                    toast.set(None);
                }
                Err(e) => fail(e),
            }
            picking.set(false);
        });
    });
    let on_waiting = Callback::new(move |()| {
        let card = me.with_untracked(|m| m.as_ref().and_then(powers::waiting_card));
        dossier.set(false);
        celebrations.update(|q| q.extend(card));
    });

    // The presses run: whatever changed hands since the last look, replayed one headline at a time.
    Effect::new(move |_| {
        let Some(w) = world.get() else { return };
        let clear = ready.get() && (joined.get() || intro_done.get());
        if !clear || press.with_untracked(Option::is_some) {
            return;
        }
        let since = news_seen().unwrap_or(if stored_player_id().is_some() {
            w.tick.saturating_sub(48)
        } else {
            w.tick
        });
        set_news_seen(w.tick);
        let fresh: Vec<WorldEvent> = w.news.iter().filter(|e| e.tick > since).cloned().collect();
        if fresh.is_empty() {
            return;
        }
        // The player's own cities first: that is what they are waiting to see.
        let (mut mine, rest): (Vec<_>, Vec<_>) = fresh.into_iter().partition(|e| match &e.news {
            News::Takeover { from, to, .. } => from == engine::YOU || to == engine::YOU,
            News::Repelled { by, .. } => by == engine::YOU,
        });
        mine.truncate(PRESS_MAX);
        let room = PRESS_MAX - mine.len();
        mine.extend(rest[rest.len().saturating_sub(room)..].iter().cloned());
        let fresh = mine;
        recent.set(fresh.clone());
        unread_news.set(true);
        let n = fresh.len();
        press.set(Some((0, fresh)));
        let h = set_interval_with_handle(
            move || {
                let step = press.with_untracked(|p| p.as_ref().map_or(n + 1, |(i, _)| i + 1));
                if step > n {
                    press.set(None);
                    if let Some(h) = press_timer.get_value() {
                        h.clear();
                    }
                    return;
                }
                press.update(|p| {
                    if let Some((i, evs)) = p {
                        *i = step;
                        if let Some(ev) = evs.get(step - 1) {
                            let (city, tone) = match &ev.news {
                                News::Takeover { city, to, .. } if to == engine::YOU => {
                                    (city, Tone::Good)
                                }
                                News::Takeover { city, .. } => (city, Tone::Bad),
                                News::Repelled { city, .. } => (city, Tone::Plain),
                            };
                            if tone == Tone::Plain {
                                fx::pulse(city, tone);
                            }
                            let text = world_now.with_value(|w| {
                                w.as_ref()
                                    .map(|w| w.headline(lang.get_untracked(), &ev.news))
                            });
                            if let Some(text) = text {
                                fx::headline(city, &text, tone);
                            }
                        }
                    }
                });
            },
            PRESS_STEP,
        )
        .ok();
        press_timer.set_value(h);
    });

    view! {
        <div class="game" class:diving=move || away_in.get() class:in-world=move || in_world.get()>
            <p class="sr-only" aria-live="polite">{move || toast.get().map(|(_, text, ..)| text)}</p>
            <Transition>
            <Map3D world=shown animate lang on_pick hover mounted/>
            <TopBar me world lang paper show_lives menu unread_news calendar/>
            <LivesMenu open=show_lives lives pid playing=Signal::derive(move || joined.get()) lang/>
            <crate::wall::WallSheet lang/>
            <WorldCard country lang/>
            {move || ready.get().then(|| if joined.get() {
                view! {
                    <div class="dossier" class:open=move || dossier.get()>
                        <FilePanel me world lang fill=fill_here busy on_move dossier sheet inspect auto naming room on_waiting/>
                        <div class="rightcol">
                            <WantedPoster me lang fill=fill_here busy sheet on_move=on_rival/>
                            <CityList me world lang inspect dossier/>
                            <JobsPanel me lang/>
                            <LedgerPanel me world lang/>
                            <SignOut auth lang/>
                        </div>
                    </div>
                    // Everything under the thumb, stacked: no piece can lie over another.
                    <div class="deck">
                        <RunLine me world lang/>
                        <EmpireBar line=empire_line inspect/>
                        <Show when=move || empire_line.with(Option::is_none)>
                            <AlmostBar me lang fill=fill_here sheet dossier room/>
                        </Show>
                        <div class="deck-row">
                            <MapModes mode me dive world on_pick lang before has_before/>
                            <Show when=move || !away_in.get()>
                                <MapKeys home lang/>
                                <MyStreets home lang/>
                            </Show>
                            <TimeBar me lang busy on_move show_end/>
                        </div>
                        <ActionBar me lang on_act/>
                    </div>
                    <PlaceInspector target=inspect world me lang on_enter busy on_order/>
                    // One thing at a time: what is celebrated first, then what the last choice led to.
                    // A tap anywhere moves on.
                    {move || (situation.with(Option::is_some) && toast.with(Option::is_some)).then(|| view! {
                        <button type="button" class="read-on" on:click=move |_| toast.set(None)
                            aria-label=move || lang.get().of("Go on", "Continuer")></button>
                    })}
                    {move || situation.get().filter(|_| !celebrating.get() && !speaking.get() && !printed.get() && !telling.get()).map(|s| {
                        if s.id == engine::GANG_CARD {
                            let (title, body) = (s.title, s.body);
                            return view! {
                                <Naming lang on_done=on_gang
                                    title=Signal::derive(move || lang.get().pick(&title).to_string())
                                    body=Signal::derive(move || lang.get().pick(&body).to_string())/>
                            }.into_any();
                        }
                        let (cash, doors, only, year, new_face) = me.with_untracked(|m| {
                            m.as_ref().map_or((0, Vec::new(), Vec::new(), 0, false), |m| {
                                let new = s.speaker.as_deref().is_some_and(|who| !m.player.knows(who));
                                let only = s.choices.iter().map(|c| m.player.only_you(c)).collect();
                                (m.player.cash, m.doors.clone(), only, m.player.life.year, new)
                            })
                        });
                        view! { <SituationStage s cash doors only year new_face fill=fill_here lang on_choose/> }.into_any()
                    })}
                    <BackRoom me lang open=room/>
                    <Show when=move || naming.get()>
                        <Naming lang on_done=on_gang on_close=Callback::new(move |()| naming.set(false))
                            title=Signal::derive(move || lang.get().of("Name your gang", "Nomme ton gang").to_string())
                            body=Signal::derive(move || lang.get().of("The street already knows your face. Give it a name.", "La rue connaît déjà ton visage. Donne-lui un nom.").to_string())/>
                    </Show>
                }.into_any()
            } else if unread.get() {
                view! {
                    <section class="panel join" role="alert">
                        <h1>{move || lang.get().of("Your file is stuck at the printer", "Ton dossier est coincé à l'imprimerie")}</h1>
                        <p>{move || lang.get().of("Your life is safe, but it could not be read just now.", "Ta vie est en sécurité, mais on n'a pas pu la lire à l'instant.")}</p>
                        <button type="button" class="primary" on:click=move |_| crate::lives::reload()>{move || lang.get().of("Try again", "Réessayer")}</button>
                    </section>
                }.into_any()
            } else if intro_done.get() && auth.get().needs_sign_in() {
                view! { <SignIn auth lang/> }.into_any()
            } else if intro_done.get() {
                view! { <JoinPanel world lang auth join_city on_join on_enter/> }.into_any()
            } else if lang_chosen.get() {
                view! { <Intro lang on_done=Callback::new(move |_| intro_done.set(true))/> }.into_any()
            } else {
                let on_pick = Callback::new(move |l: Lang| {
                    lang.set(l);
                    lang_chosen.set(true);
                });
                view! { <LangPick suggested=browser_lang() on_pick/> }.into_any()
            })}
            <RecapCard recap=away lang fill=fill_here weekly on_paper=Callback::new(move |_| paper.set(true))/>
            {move || (ready.get() && joined.get()).then(|| view! { <LifeCards me lang fill=fill_here year show_end show_lives busy on_move/> })}
            <WeekChange passing lang/>
            <CalendarSheet me lang fill=fill_here open=calendar on_go/>
            <Celebration queue=celebrations lang fill=fill_here me picking on_power/>
            <HoverCard hover world me lang/>
            <Show when=move || away_in.get()>
                <DiveBar dive place world me lang/>
            </Show>
            <PlaceScene place city=dive world me lang on_act on_spend on_case/>
            <SpotScene place city=dive world me lang inspect team on_take on_order/>
            <Runs me world lang mounted busy wait=run_waits on_run/>
            {move || joined.get().then(|| view! { <CornerSheet open=sheet me world lang fill=fill_here on_take on_spend/> })}
            {move || toast.get().map(|(_, text, tone, who)| {
                let life = read_time(&text);
                let on_close = Callback::new(move |_| toast.set(None));
                view! { <Callout speaker=who text tone lang life on_close/> }
            })}
            {move || paper.get().then(|| world.get().map(|w| {
                let (week, goal) = me.with_untracked(|m| {
                    m.as_ref().map_or((None, None), |m| {
                        let (goal, _) = world_now.with_value(|w| empire::next_step(w.as_ref(), m));
                        (m.player.weeks.last().cloned(), Some(goal))
                    })
                });
                match (week, goal) {
                    (Some(week), Some(goal)) => view! { <Paper w lang open=paper week goal fill=fill_here/> }.into_any(),
                    (None, Some(goal)) => view! { <Paper w lang open=paper goal fill=fill_here/> }.into_any(),
                    _ => view! { <Paper w lang open=paper/> }.into_any(),
                }
            }))}
            </Transition>
        </div>
    }
}

/// A country still under the fog, tapped on the map: what it is and when it opens.
#[component]
fn WorldCard(country: RwSignal<Option<(String, String)>>, lang: RwSignal<Lang>) -> impl IntoView {
    move || {
        let (_, title) = country.get()?;
        let l = lang.get();
        let body = l.of(
            "Coming soon. A later chapter of the campaign: your story starts in America.",
            "Bientôt. Un prochain chapitre de la campagne : ton histoire commence en Amérique.",
        );
        Some(view! {
            <aside class="world-card" aria-live="polite">
                <h2>{title}</h2>
                <p>{body}</p>
                <button class="back-ink" on:click=move |_| fx::leave_world()>
                    {l.of("Back to America", "Retour en Amérique")}
                </button>
                <small class="world-credit">{map3d::ATLAS_CREDIT}</small>
            </aside>
        })
    }
}

#[component]
fn TopBar(
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
    paper: RwSignal<bool>,
    show_lives: RwSignal<bool>,
    menu: RwSignal<bool>,
    unread_news: RwSignal<bool>,
    calendar: RwSignal<bool>,
) -> impl IntoView {
    Effect::new(move |_| {
        if paper.get() {
            unread_news.set(false);
        }
    });
    view! {
        <header class="topbar">
            <span class="brand">"The Daily Ledger"</span>
            <div class="topdate">
                <DateBlock me lang open=calendar/>
                {move || world.get().filter(|_| me.with(Option::is_none)).map(|w| {
                    let (date, era) = (w.date, w.era);
                    view! {
                        <b class="stamp">{move || i18n::day(lang.get(), &date)}</b>
                        <span class="era">{move || i18n::era(lang.get(), era)}</span>
                    }
                })}
            </div>
            <SoundControl lang/>
            <button type="button" class="menu-btn" class:unread=move || unread_news.get()
                aria-expanded=move || menu.get().to_string()
                on:click=move |_| menu.update(|m| *m = !*m)>
                {move || if menu.get() { lang.get().of("Close", "Fermer") } else { "Menu" }}
            </button>
            <Show when=move || menu.get()>
                <div class="menu-away" on:click=move |_| menu.set(false)></div>
                // Any choice closes the menu.
                <nav class="topnav" on:click=move |_| menu.set(false)>
                    <button type="button" class:unread=move || unread_news.get() on:click=move |_| paper.set(true)>
                        {move || t(lang.get(), Key::Paper)}
                    </button>
                    // One map: this flies back over America and closes a fogged country's card.
                    <button type="button" on:click=move |_| fx::leave_world()>{move || t(lang.get(), Key::WholeCountry)}</button>
                    <button type="button" on:click=move |_| show_lives.set(true)>{move || lang.get().of("Lives", "Vies")}</button>
                    <button type="button" on:click=move |_| lang.update(|l| *l = if *l == Lang::En { Lang::Fr } else { Lang::En })>
                        {move || t(lang.get(), Key::SwitchLang)}
                    </button>
                </nav>
            </Show>
            <Show when=move || me.with(Option::is_some)>
                <ResourceBar me lang/>
            </Show>
        </header>
    }
}

/// One row of mutually exclusive choices on the join screen.
fn pick_row(
    lang: RwSignal<Lang>,
    gender: Signal<Gender>,
    value: RwSignal<&'static str>,
    legend: Key,
    options: &'static [(&'static str, Key, Option<Key>)],
) -> impl IntoView {
    let say = move |k: Key| engine::gendered(t(lang.get(), k), gender.get());
    view! {
        <div class="pick-row" role="radiogroup" aria-label=move || say(legend)>
            {options
                .iter()
                .map(|&(id, label, fx)| {
                    view! {
                        <button type="button" role="radio" class="pick"
                            tabindex=move || if value.get() == id { "0" } else { "-1" }
                            aria-checked=move || (value.get() == id).to_string()
                            on:click=move |_| value.set(id)>
                            <b>{move || say(label)}</b>
                            {fx.map(|fx| view! { <small>{move || say(fx)}</small> })}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Easy, medium or hard: one short line each. The story is the same.
fn difficulty_row(lang: RwSignal<Lang>, value: RwSignal<Difficulty>) -> impl IntoView {
    view! {
        <div class="pick-row" role="radiogroup" aria-label=move || lang.get().of("How hard?", "Quelle difficulté ?")>
            {Difficulty::ALL
                .into_iter()
                .map(|d| {
                    view! {
                        <button type="button" role="radio" class="pick"
                            tabindex=move || if value.get() == d { "0" } else { "-1" }
                            aria-checked=move || (value.get() == d).to_string()
                            on:click=move |_| value.set(d)>
                            <b>{move || lang.get().pick(&d.name()).to_string()}</b>
                            <small>{move || lang.get().pick(&d.line()).to_string()}</small>
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

const GENDERS: &[(&str, Key, Option<Key>)] = &[
    ("man", Key::GenderMan, None),
    ("woman", Key::GenderWoman, None),
    ("nonbinary", Key::GenderNonBinary, None),
];
const BACKGROUNDS: &[(&str, Key, Option<Key>)] = &[
    ("block", Key::FromBlock, Some(Key::FromBlockFx)),
    ("juvie", Key::FromJuvie, Some(Key::FromJuvieFx)),
    ("greyhound", Key::FromGreyhound, Some(Key::FromGreyhoundFx)),
];
const TEMPERS: &[(&str, Key, Option<Key>)] = &[
    ("cool", Key::TemperCool, Some(Key::TemperCoolFx)),
    ("hothead", Key::TemperHothead, Some(Key::TemperHotheadFx)),
    ("smooth", Key::TemperSmooth, Some(Key::TemperSmoothFx)),
    ("careful", Key::TemperCareful, Some(Key::TemperCarefulFx)),
];

#[component]
fn JoinPanel(
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
    auth: RwSignal<Account>,
    join_city: RwSignal<Option<String>>,
    on_join: Callback<JoinForm>,
    on_enter: Callback<String>,
) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let nickname = RwSignal::new(String::new());
    let gender_id = RwSignal::new("man");
    let portrait = RwSignal::new(PORTRAITS[0]);
    let background = RwSignal::new("block");
    let temper = RwSignal::new("cool");
    let difficulty = RwSignal::new(Difficulty::default());
    let keepsake = RwSignal::new(String::new());
    let on_city_step = RwSignal::new(false);
    let gender = Signal::derive(move || match gender_id.get() {
        "woman" => Gender::Woman,
        "nonbinary" => Gender::NonBinary,
        _ => Gender::Man,
    });
    let tx = move |k: Key| move || t(lang.get(), k);

    let options = move || {
        world.get().map(|w| {
            let mut cities = w.cities.clone();
            cities.sort_by(|a, b| a.name.cmp(&b.name));
            cities
                .into_iter()
                .map(|c| {
                    let id = c.id.clone();
                    let selected = move || join_city.get().as_deref() == Some(id.as_str());
                    view! { <option value=c.id.clone() selected=selected>{format!("{}, {}", c.name, c.state)}</option> }
                })
                .collect_view()
        })
    };

    let owner = move || {
        let w = world.get()?;
        let c = w.city(&join_city.get()?)?.clone();
        let p = w.power(&c.owner)?.clone();
        let name = p.name.clone();
        let (id, city) = (c.id.clone(), c.name.clone());
        Some(view! {
            <p class="owner">
                <Logo id=p.id.clone() size=44/>
                <span>{move || format!("{} · {}", lang.get().pick(&name), p.boss)}</span>
            </p>
            <button type="button" class="enter-city" on:click=move |_| on_enter.run(id.clone())>
                {move || t(lang.get(), Key::EnterCity).replace("{city}", &city)}
            </button>
        })
    };

    let faces = move || {
        PORTRAITS
            .iter()
            .map(|&id| {
                view! {
                    <button type="button" role="radio" class="face"
                        aria-label=move || i18n::face(lang.get(), id)
                        tabindex=move || if portrait.get() == id { "0" } else { "-1" }
                        aria-checked=move || (portrait.get() == id).to_string()
                        on:click=move |_| portrait.set(id)>
                        <img src=format!("/cast/{id}.webp") alt="" width="64" height="70"/>
                    </button>
                }
            })
            .collect_view()
    };

    let next = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        on_city_step.set(true);
    };
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        on_join.run(JoinForm {
            name: name.get_untracked(),
            nickname: nickname.get_untracked(),
            city: String::new(),
            gender: gender_id.get_untracked().into(),
            portrait: portrait.get_untracked().into(),
            background: background.get_untracked().into(),
            temperament: temper.get_untracked().into(),
            difficulty: difficulty.get_untracked().id().into(),
            keepsake: keepsake.get_untracked(),
        });
    };

    view! {
        <section class="panel join">
            <img class="join-face" src=move || format!("/cast/{}.webp", portrait.get()) alt=""/>
            <Show
                when=move || on_city_step.get()
                fallback=move || view! {
                    <h1>{tx(Key::WhoTitle)}</h1>
                    <p>{tx(Key::WhoBody)}</p>
                    <form class="who" on:submit=next>
                        <label>
                            <span>{tx(Key::JoinName)}</span>
                            <input type="text" required maxlength="24" autocomplete="off" prop:value=name on:input=move |ev| name.set(event_target_value(&ev))/>
                        </label>
                        <label>
                            <span>{tx(Key::JoinNickname)}</span>
                            <input type="text" maxlength="24" autocomplete="off" prop:value=nickname on:input=move |ev| nickname.set(event_target_value(&ev))/>
                        </label>
                        <fieldset>
                            <legend>{tx(Key::WhoGender)}</legend>
                            {pick_row(lang, gender, gender_id, Key::WhoGender, GENDERS)}
                        </fieldset>
                        <fieldset>
                            <legend>{tx(Key::WhoFace)}</legend>
                            <div class="faces" role="radiogroup" aria-label=tx(Key::WhoFace)>{faces()}</div>
                        </fieldset>
                        <fieldset>
                            <legend>{tx(Key::WhoFrom)}</legend>
                            {pick_row(lang, gender, background, Key::WhoFrom, BACKGROUNDS)}
                        </fieldset>
                        <fieldset>
                            <legend>{tx(Key::WhoTemper)}</legend>
                            {pick_row(lang, gender, temper, Key::WhoTemper, TEMPERS)}
                        </fieldset>
                        <button type="submit" class="primary">{tx(Key::WhoNext)}</button>
                    </form>
                }
            >
                <h1>{tx(Key::JoinTitle)}</h1>
                <p>{tx(Key::JoinBody)}</p>
                <form on:submit=submit>
                    <label>
                        <span>{tx(Key::JoinCity)}</span>
                        <select on:change=move |ev| {
                            let v = event_target_value(&ev);
                            join_city.set((!v.is_empty()).then_some(v));
                        }>
                            <option value="" selected=move || join_city.get().is_none()>{tx(Key::JoinPickOnMap)}</option>
                            {options}
                        </select>
                    </label>
                    {owner}
                    <crate::wall::PocketPicker lang value=keepsake/>
                    <fieldset>
                        <legend>{move || lang.get().of("How hard?", "Quelle difficulté ?")}</legend>
                        {difficulty_row(lang, difficulty)}
                    </fieldset>
                    <button type="submit" class="primary" disabled=move || join_city.get().is_none()>{tx(Key::JoinGo)}</button>
                </form>
                <button type="button" class="link back" on:click=move |_| on_city_step.set(false)>{tx(Key::WhoBack)}</button>
                <p class="hint">{tx(Key::Hint)}</p>
            </Show>
            // A guest without a life has no file to sign in from.
            {move || auth.get().guest.then(|| view! { <SignOut auth lang/> })}
        </section>
    }
}

#[component]
fn FilePanel(
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    busy: RwSignal<bool>,
    on_move: Callback<Move>,
    dossier: RwSignal<bool>,
    sheet: RwSignal<Option<String>>,
    inspect: RwSignal<Option<(String, String)>>,
    auto: RwSignal<bool>,
    naming: RwSignal<bool>,
    room: RwSignal<bool>,
    /// Opens the choice of a power that waits.
    on_waiting: Callback<()>,
) -> impl IntoView {
    let tx = move |k: Key| move || t(lang.get(), k);
    let get = move |f: fn(&PlayerView) -> i64| {
        Signal::derive(move || me.with(|m| m.as_ref().map_or(0, f)))
    };
    // Cash, respect, rank, pressure, corners and energy live in the strip at the top.
    let standing = get(|v| v.player.standing.into());
    let name = move || {
        me.with(|m| {
            m.as_ref()
                .map(|m| (m.player.name.clone(), m.player.nickname.clone()))
        })
    };
    let place = move || {
        me.with(|m| {
            let m = m.as_ref()?;
            let city = world.with(|w| w.as_ref()?.city(&m.player.city).map(|c| c.name.clone()))?;
            Some(format!("{city} · {}", powers::rank(lang.get(), m)))
        })
    };
    // The gang under its own colour; a life older than gang names is offered one.
    let gang = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()
                .filter(|m| !m.first_night)
                .map(|m| m.player.gang.clone())
        })
    });
    let question = move || me.with(|m| m.as_ref()?.player.question());
    let crew = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()
                .map(|m| m.player.crew.clone())
                .unwrap_or_default()
        })
    });

    view! {
        <section class="panel file">
            <header>
                <img class="avatar" src=move || {
                    let face = me.with(|m| m.as_ref().map(|m| m.player.identity.portrait.clone()));
                    format!("/cast/{}.webp", face.unwrap_or_else(|| PORTRAITS[0].into()))
                } alt=""/>
                <div>
                    <h2>
                        {move || name().map(|(n, _)| n)}
                        {move || name().filter(|(_, k)| !k.is_empty()).map(|(_, k)| view! { <span class="nick">{format!(" \u{201c}{k}\u{201d}")}</span> })}
                    </h2>
                    {move || gang.get().map(|g| match g {
                        Some(g) => view! { <p class="gang-tag" style=format!("--gang: {}", g.color)>{g.name}</p> }.into_any(),
                        None => view! {
                            <button type="button" class="gang-tag none" on:click=move |_| { dossier.set(false); naming.set(true); }>
                                {move || lang.get().of("Name your gang", "Nommer ton gang")}
                            </button>
                        }.into_any(),
                    })}
                    <p class="where">{place}</p>
                </div>
                <button type="button" class="file-toggle" aria-expanded=move || dossier.get().to_string()
                    on:click=move |_| dossier.update(|d| *d = !*d)>
                    // With room the file never closes: the button opens the second column.
                    {move || {
                        let (l, open) = (lang.get(), dossier.get());
                        let (tight, roomy) = if open {
                            (l.of("Close", "Fermer"), l.of("Less", "Moins"))
                        } else {
                            (l.of("File", "Dossier"), l.of("More", "Plus"))
                        };
                        view! {
                            <span class="when-tight">{tight}</span>
                            <span class="when-roomy">{roomy}</span>
                        }
                    }}
                </button>
            </header>
            <LifePanel me lang fill/>
            <powers::StreetFile me lang on_open=on_waiting/>
            <dl class="esteem">
                <dt>{tx(Key::Standing)}</dt><dd>{standing}</dd>
            </dl>
            {move || {
                let l = lang.get();
                let (text, city, corner, target) = me.with(|m| {
                    m.as_ref().map(|m| {
                        let (goal, target) = world.with(|w| empire::next_step(w.as_ref(), m));
                        (
                            l.pick(&goal).to_string(),
                            m.player.city.clone(),
                            m.player.goal_corner().map(|c| c.id.clone()),
                            target,
                        )
                    })
                })?;
                let text = world.with(|w| crate::game::fill(&text, l, w.as_ref(), &city));
                let next = l.of("Next", "Prochaine étape");
                if let Some(id) = target {
                    return Some(view! {
                        <button type="button" class="goal" on:click=move |_| { dossier.set(false); inspect.set(Some(("city".into(), id.clone()))); }>
                            <span>{next}</span>{text}
                        </button>
                    }.into_any());
                }
                Some(match corner {
                    Some(id) => view! {
                        <button type="button" class="goal" on:click=move |_| { dossier.set(false); sheet.set(Some(id.clone())); }>
                            <span>{next}</span>{text}
                        </button>
                    }.into_any(),
                    None if me.with(|m| m.as_ref().is_some_and(|m| m.player.room_is_goal())) => view! {
                        <button type="button" class="goal" on:click=move |_| room.set(true)>
                            <span>{next}</span>{text}
                        </button>
                    }.into_any(),
                    None => view! { <p class="goal"><span>{next}</span>{text}</p> }.into_any(),
                })
            }}
            <RoomRow me lang open=room/>
            // The one thing the player still doesn't know.
            {move || question().map(|q| view! {
                <p class="question"><span>{move || lang.get().of("The question", "La question")}</span>{move || { let l = lang.get(); l.contract(l.pick(&q).to_string()) }}</p>
            })}
            {move || {
                let (threat, city) = me.with(|m| m.as_ref().map(|m| (m.player.threat, m.player.city.clone())))?;
                let threat = threat?;
                let l = lang.get();
                let key = match threat.kind {
                    ThreatKind::Raid => Key::ThreatRaid,
                    ThreatKind::Rivals => Key::ThreatRivals,
                };
                let text = world.with(|w| {
                    let n = threat.due.saturating_sub(w.as_ref().map_or(0, |w| w.tick)).max(1);
                    crate::game::fill(t(l, key), l, w.as_ref(), &city).replace("{n}", &n.to_string())
                });
                Some(view! { <p class="threat"><b>"!"</b>{text}</p> })
            }}
            <play::ModeSwitch auto lang/>
            <RetireButton me lang busy on_move/>
            <h3>{tx(Key::Crew)}</h3>
            <Show when=move || crew.with(|c| !c.is_empty()) fallback=move || view! { <p class="empty">{tx(Key::NoCrew)}</p> }>
                <crew::CrewList crew lang/>
            </Show>
        </section>
    }
}

#[component]
fn LedgerPanel(
    me: RwSignal<Option<PlayerView>>,
    world: Signal<Option<WorldView>>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let entries = Memo::new(move |_| {
        me.with(|m| {
            m.as_ref()
                .map(|m| {
                    m.player
                        .ledger
                        .iter()
                        .rev()
                        .take(8)
                        .cloned()
                        .collect::<Vec<Entry>>()
                })
                .unwrap_or_default()
        })
    });
    let city = move || {
        me.with_untracked(|m| {
            m.as_ref()
                .map(|m| m.player.city.clone())
                .unwrap_or_default()
        })
    };
    view! {
        <section class="panel ledger">
            <h3>{move || t(lang.get(), Key::Ledger)}</h3>
            <Show when=move || entries.with(|e| !e.is_empty()) fallback=move || view! { <p class="empty">{move || t(lang.get(), Key::LedgerEmpty)}</p> }>
                <ol>
                    <For each=move || entries.get() key=|e| (e.tick, e.text.en.clone()) let:e>
                        {
                            let week = e.tick / engine::TICKS_PER_WEEK + 1;
                            view! {
                                <li class=tone_class(e.tone)>
                                    <span class="wk">{move || format!("{}{week}", lang.get().of("W", "S"))}</span>
                                    <span>{move || fill(lang.get().pick(&e.text), lang.get(), world.get().as_ref(), &city())}</span>
                                </li>
                            }
                        }
                    </For>
                </ol>
            </Show>
        </section>
    }
}

#[component]
fn ActionBar(
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    on_act: Callback<Act>,
) -> impl IntoView {
    let hustle = move || me.with(|m| m.as_ref().map_or(0, |m| m.player.hustle));
    let locked = move || {
        me.with(|m| {
            m.as_ref()
                .is_none_or(|m| m.first_night || m.situation.is_some())
        })
    };
    // Before the first corner, the moves that need one stay off the table.
    let no_corner = move || me.with(|m| m.as_ref().is_none_or(|m| m.player.corners == 0));
    view! {
        <nav class="actions" class:locked=locked>
            {Act::ALL.into_iter().enumerate().map(|(i, act)| {
                let cost = act.cost();
                let empty = move || me.with(|m| m.as_ref().is_some_and(|m| match act {
                    Act::Collect => m.player.corners == 0,
                    Act::Recruit => !m.player.can_recruit(),
                    _ => false,
                }));
                view! {
                    <button style=format!("--i: {i}") hidden=move || no_corner() && empty()
                        disabled=move || locked() || hustle() < cost || empty()
                        title=move || if empty() {
                            i18n::act_blocked(lang.get(), act)
                        } else {
                            i18n::act_hint(lang.get(), act)
                        }
                        on:click=move |_| on_act.run(act)>
                        <b>{move || i18n::act_name(lang.get(), act)}</b>
                        <em class="effect">{move || if empty() {
                            i18n::act_blocked_short(lang.get(), act)
                        } else {
                            i18n::act_effect(lang.get(), act)
                        }}</em>
                        // The same tiles as the energy at the top; the ones you are missing are hollow.
                        <span class="cost">{(0..cost).map(|c| view! { <i class:short=move || { c >= hustle() }></i> }).collect_view()}</span>
                    </button>
                }
            }).collect_view()}
        </nav>
    }
}

#[component]
fn HoverCard(
    hover: RwSignal<Option<Hover>>,
    world: Signal<Option<WorldView>>,
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    move || {
        let h = hover.get()?;
        let w = world.get()?;
        let (title, state) = if h.kind == "city" {
            let c = w.city(&h.id)?;
            (format!("{}, {}", c.name, c.state), c.state.clone())
        } else {
            let name = crate::shapes::STATES.iter().find(|s| s.abbr == h.id)?.name;
            (name.to_string(), h.id.clone())
        };
        let p = if h.kind == "city" {
            w.power(&w.city(&h.id)?.owner)?
        } else {
            w.state_power(&state)?
        }
        .clone();
        let mine =
            h.kind == "city" && me.with(|m| m.as_ref().is_some_and(|m| m.player.city == h.id));
        let (name, style) = (p.name.clone(), p.style.clone());
        let l = lang.get();
        let moves: Vec<String> = w
            .intents
            .iter()
            .filter(|i| {
                if h.kind == "city" {
                    i.city == h.id
                } else {
                    w.city(&i.city).is_some_and(|c| c.state == state)
                }
            })
            .filter_map(|i| {
                let who = w.power(&i.power)?;
                Some(
                    t(l, Key::MovingIn)
                        .replace("{power}", l.pick(&who.name))
                        .replace("{city}", &w.city(&i.city)?.name)
                        .replace("{n}", &i.due.saturating_sub(w.tick).max(1).to_string()),
                )
            })
            .collect();
        Some(view! {
            <div class="hovercard" style=format!("left: {}px; top: {}px", h.x + 16.0, h.y + 16.0)>
                <h4>{title}</h4>
                <p class="power-name">
                    <Logo id=p.id.clone() size=36/>
                    {move || lang.get().pick(&name).to_string()}
                </p>
                <p>{move || format!("{}: {}", t(lang.get(), Key::Boss), p.boss)}</p>
                <p class="style">{move || lang.get().pick(&style).to_string()}</p>
                {mine.then(|| view! { <p class="mine">{move || t(lang.get(), Key::YouAreHere)}</p> })}
                {moves.into_iter().map(|m| view! { <p class="moving">{m}</p> }).collect_view()}
            </div>
        })
    }
}
