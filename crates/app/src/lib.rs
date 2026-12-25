mod about;
mod act;
mod almost;
#[cfg(feature = "ssr")]
pub mod assets;
pub mod auth;
mod backroom;
mod calendar;
mod cast;
mod crew;
mod cutin;
mod empire;
mod game;
mod gang;
mod heist;
mod homemap;
mod hood;
pub mod i18n;
mod inspect;
mod law;
mod life;
mod lives;
mod map3d;
mod modes;
mod nemesis;
mod paper;
mod place;
mod play;
mod powers;
mod privacy;
mod resbar;
mod rise;
mod runs;
#[cfg(feature = "ssr")]
pub mod saves;
mod shapes;
mod sound;
mod street;
mod wall;

use engine::{City, Era, GameDate, Intent, News, Player, Power, Rung, Situation, WorldEvent};
use leptos::prelude::*;
#[cfg(feature = "ssr")]
use leptos_meta::{HashedStylesheet, MetaTags};
use leptos_meta::{Title, provide_meta_context};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldView {
    pub tick: u64,
    pub date: GameDate,
    pub era: Era,
    pub powers: Vec<Power>,
    pub cities: Vec<City>,
    /// State abbreviation → id of the power that colors it.
    pub states: Vec<(String, String)>,
    pub intents: Vec<Intent>,
    /// Latest turf news, newest last.
    pub news: Vec<WorldEvent>,
    /// City id → players working there.
    pub crowds: Vec<(String, u32)>,
    /// The gang of the player's own rival, in the world of a life in play.
    #[serde(default)]
    pub foe: Option<String>,
    /// The gang that ran the player's own city before they won it.
    #[serde(default)]
    pub ousted: Option<String>,
    /// The player's war, as an arrow on the map: from, to.
    #[serde(default)]
    pub war: Option<(String, String)>,
}

impl WorldView {
    pub fn power(&self, id: &str) -> Option<&Power> {
        self.powers.iter().find(|p| p.id == id)
    }

    pub fn state_power(&self, abbr: &str) -> Option<&Power> {
        let (_, id) = self.states.iter().find(|(s, _)| s == abbr)?;
        self.power(id)
    }

    pub fn city(&self, id: &str) -> Option<&City> {
        self.cities.iter().find(|c| c.id == id)
    }

    /// The gang the street stories mean in `city`: its owner, or the one the player threw out.
    pub fn gang(&self, city: &str) -> Option<&Power> {
        let owner = &self.city(city)?.owner;
        let old = self.ousted.as_ref().filter(|_| owner == engine::YOU);
        self.power(old.unwrap_or(owner))
    }

    /// The map as it stood before `events`: takeovers undone, newest first.
    pub fn rewound(&self, events: &[WorldEvent]) -> WorldView {
        let mut w = self.clone();
        for e in events.iter().rev() {
            if let News::Takeover { city, from, .. } = &e.news
                && let Some(c) = w.cities.iter_mut().find(|c| &c.id == city)
            {
                c.owner = from.clone();
            }
        }
        w.states = shapes::STATES
            .iter()
            .filter_map(|s| {
                engine::state_owner(&w.powers, &w.cities, s.abbr)
                    .map(|p| (s.abbr.to_string(), p.id.clone()))
            })
            .collect();
        w
    }

    pub fn power_name(&self, lang: Lang, id: &str) -> String {
        self.power(id)
            .map(|p| lang.pick(&p.name).to_string())
            .unwrap_or_default()
    }

    /// One line of turf news, as the paper prints it.
    pub fn headline(&self, lang: Lang, news: &News) -> String {
        let line = match news {
            News::Takeover { city, from, to } => i18n::t(lang, i18n::Key::Took)
                .replace("{to}", &self.power_name(lang, to))
                .replace("{from}", &self.power_name(lang, from))
                .replace("{city}", self.city(city).map_or("", |c| &c.name)),
            News::Repelled { city, attacker, .. } => i18n::t(lang, i18n::Key::Held)
                .replace("{attacker}", &self.power_name(lang, attacker))
                .replace("{city}", self.city(city).map_or("", |c| &c.name)),
        };
        lang.contract(line)
    }
}

/// What a player may see of themselves: no hidden consequences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerView {
    pub player: Player,
    pub rung: Rung,
    pub situation: Option<Situation>,
    /// One per choice of the situation.
    pub doors: Vec<Door>,
    pub first_night: bool,
    /// The world's clock, for ages and time left inside.
    pub tick: u64,
    /// Set once the campaign is over.
    pub ending: Option<engine::Ending>,
    /// What is behind and ahead, as far as the character knows.
    #[serde(default)]
    pub agenda: engine::Agenda,
}

/// Whether a choice can be picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Door {
    Open,
    /// The player's nerves won't hold for this one: shown, but locked.
    Nerves,
    /// Belongs to another life than this one: not shown.
    Hidden,
}

/// Lives a player can keep at once.
pub const LIFE_SLOTS: u8 = 3;

/// One saved life as the slot menu shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveSummary {
    pub slot: u8,
    pub name: String,
    pub nickname: String,
    pub portrait: String,
    pub city: String,
    pub week: u64,
    pub year: i32,
    pub month: u32,
    /// Not shown any more. The servers from before `title` cannot read a summary without it.
    pub rung: Rung,
    /// What the street makes of them: "Lieutenant". Empty for a life not saved since it was added.
    #[serde(default)]
    pub title: engine::Text,
    pub corners: u32,
    pub cash: i64,
    pub respect: i32,
    #[serde(default)]
    pub age: u8,
    #[serde(default)]
    pub difficulty: engine::Difficulty,
    /// The ending's title once the life is over.
    #[serde(default)]
    pub ending: Option<engine::Text>,
    /// Unix seconds.
    pub saved_at: u64,
}

/// The slot menu: every life the player keeps, and the slot in play.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lives {
    pub lives: Vec<SaveSummary>,
    pub chosen: u8,
}

#[cfg(feature = "ssr")]
pub fn view_of(w: &engine::World) -> WorldView {
    let states = shapes::STATES
        .iter()
        .filter_map(|s| {
            w.state_owner(s.abbr)
                .map(|p| (s.abbr.to_string(), p.id.clone()))
        })
        .collect();
    WorldView {
        tick: w.tick,
        date: engine::date_at(w.tick),
        era: engine::era_at(w.tick),
        powers: w.powers.clone(),
        cities: w.cities.clone(),
        states,
        intents: w.intents.clone(),
        news: w.news.iter().rev().take(12).rev().cloned().collect(),
        crowds: w
            .cities
            .iter()
            .map(|c| {
                let n = w.players.iter().filter(|p| p.city == c.id).count();
                (c.id.clone(), n as u32)
            })
            .filter(|(_, n)| *n > 0)
            .collect(),
        foe: (w.players.first())
            .and_then(|p| p.nemesis.as_ref())
            .map(|n| n.gang.clone()),
        ousted: (w.players.first()).and_then(|p| p.empire.ousted.clone()),
        war: (w.players.first())
            .and_then(|p| p.empire.war.as_ref())
            .filter(|w| w.from != w.city)
            .map(|w| (w.from.clone(), w.city.clone())),
    }
}

#[cfg(feature = "ssr")]
fn player_view(w: &engine::World, p: &Player) -> PlayerView {
    let mut player = p.clone();
    player.scheduled.clear();
    // A paid witness does not say they will think again.
    player.law.asleep.clear();
    // What a newcomer hides stays on the server until it comes out.
    player.flags.retain(|f| !f.starts_with("met:"));
    let situation = p.situation.as_deref().and_then(engine::situation);
    let doors = situation.map_or_else(Vec::new, |s| {
        s.choices
            .iter()
            .zip(p.open_choices(s))
            .map(|(c, open)| {
                let other_life = c.requires.iter().any(|f| !p.has_flag(f))
                    || c.lacks.iter().any(|f| p.has_flag(f))
                    || c.needs_trait.as_ref().is_some_and(|t| !p.has_trait(t));
                match (open, other_life) {
                    (true, _) => Door::Open,
                    (false, true) => Door::Hidden,
                    (false, false) => Door::Nerves,
                }
            })
            .collect()
    });
    PlayerView {
        rung: p.rung(),
        situation: situation.map(|s| named(p, s)),
        doors,
        first_night: p.in_first_night(),
        tick: w.tick,
        ending: p.life.ending.as_deref().and_then(engine::ending).cloned(),
        agenda: w.agenda(p),
        player,
    }
}

/// The player's own view after a move.
#[cfg(feature = "ssr")]
fn view_for(w: &engine::World, id: &str) -> Result<PlayerView, engine::GameError> {
    w.player(id)
        .map(|p| player_view(w, p))
        .ok_or(engine::GameError::UnknownPlayer)
}

/// The Situation with `{corner}` filled in, since only the engine knows which corner is at stake.
#[cfg(feature = "ssr")]
fn named(p: &Player, s: &Situation) -> Situation {
    let mut s = s.clone();
    if s.speaker.as_deref() == Some("foe") {
        s.speaker = p.nemesis.as_ref().map(|n| n.cast_id());
    }
    s.title = p.name_corner(s.title);
    s.body = p.name_corner(s.body);
    for c in &mut s.choices {
        c.label = p.name_corner(c.label.clone());
        c.hint = p.name_corner(c.hint.clone());
        // What a choice leads to stays on the server: the page has no use for it.
        c.result = Default::default();
        c.effects.clear();
        c.later.clear();
        c.flags.clear();
        c.next = None;
        c.lost = None;
    }
    s
}

#[cfg(feature = "ssr")]
fn saves() -> Result<saves::SharedSaves, ServerFnError> {
    use_context::<saves::SharedSaves>().ok_or_else(|| ServerFnError::new("saves not available"))
}

/// Changes the player's life in play and saves it. Errors keep the engine's wording, which the
/// page translates.
#[cfg(feature = "ssr")]
async fn play<T>(
    owner: &str,
    f: impl FnOnce(&mut engine::World) -> Result<T, engine::GameError>,
) -> Result<T, ServerFnError> {
    saves()?
        .write(owner, false, |w| f(w).map_err(|e| e.to_string()))
        .await
        .map_err(ServerFnError::new)
}

/// The player's America, or the untouched one behind the join screen before a life begins.
#[server]
pub async fn get_world(id: String) -> Result<WorldView, ServerFnError> {
    let saves = saves()?;
    if let Ok(owner) = auth::ssr::player_id(id).await
        && let Some(view) = saves
            .read(&owner, |w| w.player(&owner).map(|_| view_of(w)))
            .await
            .map_err(ServerFnError::new)?
            .flatten()
    {
        return Ok(view);
    }
    Ok(view_of(saves.lobby()))
}

#[cfg(feature = "ssr")]
async fn get_me(id: String) -> Result<Option<PlayerView>, ServerFnError> {
    let Ok(id) = auth::ssr::player_id(id).await else {
        return Ok(None);
    };
    Ok(saves()?
        .read(&id, |w| view_for(w, &id).ok())
        .await
        .map_err(ServerFnError::new)?
        .flatten())
}

/// Every life the player keeps, for the slot menu. Asked at each visit.
#[server]
pub async fn list_lives(id: String) -> Result<Lives, ServerFnError> {
    auth::ssr::renew_guest().await;
    let browser = id.clone();
    let id = auth::ssr::player_id(id).await?;
    let saves = saves()?;
    // Lives begun in this browser before accounts existed follow whoever plays here now. Ids of
    // accounts and guests are never taken from the browser: only the cookie speaks for them.
    if browser != id
        && engine::valid_id(&browser)
        && !browser.starts_with(auth::ssr::ACCOUNT_PREFIX)
        && !saves
            .adopt(&browser, &id)
            .await
            .map_err(ServerFnError::new)?
    {
        eprintln!("an account is full: lives begun before accounts stay where they are");
    }
    Ok(Lives {
        lives: saves.list(&id).await.map_err(ServerFnError::new)?,
        chosen: saves.chosen(&id).await.map_err(ServerFnError::new)?,
    })
}

/// What the page needs to know as it opens.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Arrival {
    pub status: auth::Account,
    pub kept: Option<Lives>,
    pub me: Option<PlayerView>,
    /// The life could not be read this time; it may well exist.
    pub unread: bool,
}

/// Who plays, their lives and the one in play, in one trip.
#[server]
pub async fn arrive(id: String) -> Result<Arrival, ServerFnError> {
    // The lives come first: they bring along those begun before accounts, see `list_lives`.
    let kept = list_lives(id.clone()).await.ok();
    let me = get_me(id).await;
    Ok(Arrival {
        status: auth::status().await,
        kept,
        unread: me.is_err(),
        me: me.unwrap_or_default(),
    })
}

/// The front pages of every life this player finished, erased ones too.
#[server]
pub async fn read_wall(id: String) -> Result<engine::Wall, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    saves()?.wall(&id).await.map_err(ServerFnError::new)
}

/// Plays the life in `slot` from now on: an empty slot starts a new one at the join screen.
#[server]
pub async fn pick_life(id: String, slot: u8) -> Result<(), ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    saves()?.choose(&id, slot).await.map_err(ServerFnError::new)
}

/// Erases the life in `slot` for good.
#[server]
pub async fn erase_life(id: String, slot: u8) -> Result<(), ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    if !(1..=saves::SLOTS).contains(&slot) {
        return Err(ServerFnError::new("bad slot"));
    }
    saves()?.delete(&id, slot).await.map_err(ServerFnError::new)
}

/// Ends the week: the world plays out the rest of it and a new one begins.
#[server]
pub async fn end_week(id: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        w.end_week(&id)?;
        view_for(w, &id)
    })
    .await
}

/// Leaves town, or sits out a sentence, until something needs the player.
#[server]
pub async fn fast_forward(id: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        let most = w.player(&id).map_or(0, |p| p.longest_skip());
        w.fast_forward(&id, most)?;
        view_for(w, &id)
    })
    .await
}

/// Answers a promotion offer.
#[server]
pub async fn promotion(id: String, accept: bool) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        if accept {
            w.accept_promotion(&id)?;
        } else {
            w.decline_promotion(&id)?;
        }
        view_for(w, &id)
    })
    .await
}

/// Steps away for good in old age: the story ends here.
#[server]
pub async fn retire(id: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        w.retire(&id)?;
        view_for(w, &id)
    })
    .await
}

/// The heir steps in with the face the player gives them.
#[server]
pub async fn meet_heir(
    id: String,
    gender: String,
    portrait: String,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        w.meet_heir(&id, &gender, &portrait)?;
        view_for(w, &id)
    })
    .await
}

#[server]
pub async fn join_game(id: String, form: JoinForm) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let who = engine::Identity::parse(
        &form.gender,
        &form.portrait,
        &form.background,
        &form.temperament,
    )
    .ok_or_else(|| ServerFnError::new("bad identity"))?;
    let difficulty = engine::Difficulty::parse(&form.difficulty).unwrap_or_default();
    let saves = saves()?;
    let owned = !form.keepsake.is_empty()
        && (saves.wall(&id).await)
            .map_err(ServerFnError::new)?
            .owns(&form.keepsake);
    saves
        .write(&id, true, |w| {
            w.join_as(&id, &form.name, &form.nickname, &form.city, who, difficulty)
                .map_err(|e| e.to_string())?;
            // Refused when this life has already begun: joining again changes nothing.
            if owned {
                let _ = w.carry_keepsake(&id, &form.keepsake);
            }
            view_for(w, &id).map_err(|e| e.to_string())
        })
        .await
        .map_err(ServerFnError::new)
}

/// Everything the join screen sends. The identity fields are checked by `Identity::parse`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct JoinForm {
    pub name: String,
    pub nickname: String,
    pub city: String,
    pub gender: String,
    pub portrait: String,
    pub background: String,
    pub temperament: String,
    /// easy, medium or hard; anything else, or nothing, is medium.
    #[serde(default)]
    pub difficulty: String,
    /// The keepsake of another life to start with, or nothing.
    #[serde(default)]
    pub keepsake: String,
}

/// The player's own move against their rival.
#[server]
pub async fn move_on_rival(id: String, what: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let what = engine::FoeMove::parse(&what).ok_or_else(|| ServerFnError::new("unknown action"))?;
    play(&id, |w| {
        w.foe_move(&id, what)?;
        view_for(w, &id)
    })
    .await
}

#[server]
pub async fn hustle(id: String, act: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let act = engine::Act::parse(&act).ok_or_else(|| ServerFnError::new("unknown action"))?;
    play(&id, |w| {
        w.act(&id, act)?;
        view_for(w, &id)
    })
    .await
}

/// Answers a card. `result` is how it went when the choice was played by hand (`engine::Played`);
/// without it, the odds decide.
#[server]
pub async fn decide(
    id: String,
    situation: String,
    choice: usize,
    result: Option<String>,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let played: Option<engine::Played> = result
        .map(|r| serde_json::from_str(&r).map_err(|_| ServerFnError::new("bad result")))
        .transpose()?;
    play(&id, |w| {
        match &played {
            Some(played) => w.choose_played(&id, &situation, choice, played)?,
            None => w.choose(&id, &situation, choice)?,
        };
        view_for(w, &id)
    })
    .await
}

/// Deals the game of a choice that is played by hand; nothing when it is only read.
#[server]
pub async fn open_scene(
    id: String,
    situation: String,
    choice: usize,
) -> Result<Option<engine::Opening>, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| w.scene_open(&id, &situation, choice)).await
}

/// Buys the next thing for the gang's room.
#[server]
pub async fn buy_thing(id: String, thing: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        w.buy_thing(&id, &thing)?;
        view_for(w, &id)
    })
    .await
}

/// Gives the gang its name and its colour. `card` answers the opening's card in the same move.
#[server]
pub async fn name_gang(
    id: String,
    name: String,
    color: String,
    card: bool,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        w.name_gang(&id, &name, &color)?;
        if card {
            w.choose(&id, engine::GANG_CARD, 0)?;
        }
        view_for(w, &id)
    })
    .await
}

/// Takes one of the two powers a level offers.
#[server]
pub async fn pick_power(id: String, power: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        w.pick_power(&id, &power)?;
        view_for(w, &id)
    })
    .await
}

/// Goes after one named corner with Force, Pay or Talk. `crew` names who goes to a gang's place.
#[server]
pub async fn take_corner(
    id: String,
    corner: String,
    approach: String,
    crew: String,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let approach =
        engine::Approach::parse(&approach).ok_or_else(|| ServerFnError::new("unknown approach"))?;
    play(&id, |w| {
        w.take_corner_with(&id, &corner, approach, &crew)?;
        view_for(w, &id)
    })
    .await
}

/// Deals the short game of an action: `None` when there is nothing to play and the plain action
/// has the answer. `corner` and `approach` matter for `TakeCorner` only.
#[server]
pub async fn play_open(
    id: String,
    act: String,
    corner: String,
    approach: String,
    crew: String,
) -> Result<Option<engine::Opening>, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let act = engine::Act::parse(&act).ok_or_else(|| ServerFnError::new("unknown action"))?;
    let approach =
        engine::Approach::parse(&approach).ok_or_else(|| ServerFnError::new("unknown approach"))?;
    play(&id, |w| {
        w.play_open_with(&id, act, &corner, approach, &crew)
    })
    .await
}

/// Pays out a game that was played: `result` is what the page says happened (`engine::Played`),
/// checked and clamped by the engine.
#[server]
pub async fn play_act(
    id: String,
    act: String,
    corner: String,
    approach: String,
    crew: String,
    result: String,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let act = engine::Act::parse(&act).ok_or_else(|| ServerFnError::new("unknown action"))?;
    let approach =
        engine::Approach::parse(&approach).ok_or_else(|| ServerFnError::new("unknown approach"))?;
    let played: engine::Played =
        serde_json::from_str(&result).map_err(|_| ServerFnError::new("bad result"))?;
    play(&id, |w| {
        w.play_act_with(&id, act, &corner, approach, &crew, &played)?;
        view_for(w, &id)
    })
    .await
}

/// Spends cash on a named corner (`Scout`, `Front`, `Safehouse`) or on the crew and the Law
/// (`Lawyer`, `Doctor`, with an empty corner).
#[server]
pub async fn spend_money(
    id: String,
    what: String,
    corner: String,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let what = engine::Spend::parse(&what).ok_or_else(|| ServerFnError::new("unknown spend"))?;
    play(&id, |w| {
        w.spend(&id, what, &corner)?;
        view_for(w, &id)
    })
    .await
}

/// Answers a card on the wall of the precinct; `who` is the one who takes the fall.
#[server]
pub async fn answer_case(
    id: String,
    card: u32,
    answer: String,
    who: String,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let answer =
        engine::Answer::parse(&answer).ok_or_else(|| ServerFnError::new("unknown answer"))?;
    play(&id, |w| {
        w.answer_case(&id, card, answer, &who)?;
        view_for(w, &id)
    })
    .await
}

/// An order for the empire: a war, reinforcements, a policy, a lieutenant, a pact. JSON `Order`.
#[server]
pub async fn empire_order(id: String, order: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let order: engine::Order =
        serde_json::from_str(&order).map_err(|_| ServerFnError::new("unknown order"))?;
    play(&id, |w| {
        w.order(&id, order)?;
        view_for(w, &id)
    })
    .await
}

/// What the map imports, named up front so the browser fetches it behind the game.
#[cfg(feature = "ssr")]
const MODULES: [&str; 29] = [
    "/js/map.js",
    "/js/labels.js",
    "/vendor/three/addons/loaders/SVGLoader.js",
    "/vendor/three/addons/controls/OrbitControls.js",
    "/vendor/three/addons/lines/LineSegments2.js",
    "/vendor/three/addons/lines/LineSegmentsGeometry.js",
    "/vendor/three/addons/lines/LineMaterial.js",
    "/vendor/three/three.module.min.js",
    "/vendor/three/three.core.js",
    "/js/turf.js",
    "/js/dive.js",
    "/js/home.js",
    "/js/blocks.js",
    "/js/skyline.js",
    "/js/atlas.js",
    "/js/brick.js",
    "/js/citykit.js",
    "/js/corners.js",
    "/js/places.js",
    "/js/dress.js",
    "/js/town.js",
    "/js/townkit.js",
    "/js/outside.js",
    "/js/life.js",
    "/js/air.js",
    "/js/folk.js",
    "/js/traffic.js",
    "/js/train.js",
    "/js/windows.js",
];

/// Google's proof that this site is ours. The whole tag Google gives works as well as its code.
#[cfg(feature = "ssr")]
fn site_proof() -> Option<String> {
    let v = std::env::var("GOOGLE_SITE_VERIFICATION").ok()?;
    let code = v.rsplit("content=").next()?;
    let code = code.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_');
    (!code.is_empty()).then(|| code.to_owned())
}

#[cfg(feature = "ssr")]
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
                <meta name="description" content="Corner to Coast is a free crime strategy game about one life, from a single corner in 1980 to the whole country."/>
                {site_proof().map(|v| view! { <meta name="google-site-verification" content=v/> })}
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
                <HashedStylesheet id="leptos" options=options.clone()/>
                <script type="importmap" inner_html=assets::import_map()></script>
                <script defer src=assets::url("/js/first.js")></script>
                <HydrationScripts options=options.clone()/>
                {MODULES.iter().map(|m| view! { <link rel="modulepreload" fetchpriority="low" href=assets::url(m)/> }).collect_view()}
                <script type="module" src=assets::url("/js/dialogs.js")></script>
                <AutoReload options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Title text="Corner to Coast · The Daily Ledger"/>
        <Router>
            <Routes fallback=|| "Page not found.">
                <Route path=path!("") view=game::GameScreen/>
                <Route path=path!("about") view=about::AboutPage/>
                <Route path=path!("privacy") view=privacy::PrivacyPage/>
            </Routes>
        </Router>
    }
}

#[component]
pub fn Logo(id: String, #[prop(default = 40)] size: u32) -> impl IntoView {
    view! { <img class="logo" src=format!("/logos/{id}.svg") alt="" width=size height=size/> }
}

#[server]
pub async fn recap(id: String) -> Result<engine::Recap, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| w.recap(&id)).await
}
