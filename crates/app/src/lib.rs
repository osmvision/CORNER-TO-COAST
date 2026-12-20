pub mod auth;
mod cast;
mod cutin;
mod game;
mod hood;
pub mod i18n;
mod inspect;
mod lives;
mod map3d;
mod modes;
mod paper;
mod place;
mod privacy;
mod resbar;
mod rise;
#[cfg(feature = "ssr")]
pub mod saves;
mod shapes;
mod sound;

use engine::{City, Era, GameDate, Intent, News, Player, Power, Rung, Situation, WorldEvent};
use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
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
        match news {
            News::Takeover { city, from, to } => i18n::t(lang, i18n::Key::Took)
                .replace("{to}", &self.power_name(lang, to))
                .replace("{from}", &self.power_name(lang, from))
                .replace("{city}", self.city(city).map_or("", |c| &c.name)),
            News::Repelled { city, attacker, .. } => i18n::t(lang, i18n::Key::Held)
                .replace("{attacker}", &self.power_name(lang, attacker))
                .replace("{city}", self.city(city).map_or("", |c| &c.name)),
        }
    }
}

/// What a player may see of themselves: no hidden consequences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerView {
    pub player: Player,
    pub rung: Rung,
    pub situation: Option<Situation>,
    pub first_night: bool,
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
    pub rung: Rung,
    pub corners: u32,
    pub cash: i64,
    pub respect: i32,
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
    }
}

#[cfg(feature = "ssr")]
fn player_view(p: &Player) -> PlayerView {
    let mut player = p.clone();
    player.scheduled.clear();
    PlayerView {
        rung: p.rung(),
        situation: p
            .situation
            .as_deref()
            .and_then(engine::situation)
            .map(|s| named(p, s)),
        first_night: p.in_first_night(),
        player,
    }
}

/// The Situation with `{corner}` filled in, since only the engine knows which corner is at stake.
#[cfg(feature = "ssr")]
fn named(p: &Player, s: &Situation) -> Situation {
    let mut s = s.clone();
    s.title = p.name_corner(s.title);
    s.body = p.name_corner(s.body);
    for c in &mut s.choices {
        c.label = p.name_corner(c.label.clone());
        c.hint = p.name_corner(c.hint.clone());
        c.result = p.name_corner(c.result.clone());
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

#[server]
pub async fn get_me(id: String) -> Result<Option<PlayerView>, ServerFnError> {
    let Ok(id) = auth::ssr::player_id(id).await else {
        return Ok(None);
    };
    Ok(saves()?
        .read(&id, |w| w.player(&id).map(player_view))
        .await
        .map_err(ServerFnError::new)?
        .flatten())
}

/// Every life the player keeps, for the slot menu.
#[server]
pub async fn list_lives(id: String) -> Result<Lives, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let saves = saves()?;
    Ok(Lives {
        lives: saves.list(&id).await.map_err(ServerFnError::new)?,
        chosen: saves.chosen(&id).await.map_err(ServerFnError::new)?,
    })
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
        Ok(player_view(w.player(&id).expect("played the week")))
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
    saves()?
        .write(&id, true, |w| {
            w.join_as(&id, &form.name, &form.nickname, &form.city, who)
                .map(player_view)
                .map_err(|e| e.to_string())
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
}

#[server]
pub async fn hustle(id: String, act: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let act = engine::Act::parse(&act).ok_or_else(|| ServerFnError::new("unknown action"))?;
    play(&id, |w| {
        w.act(&id, act)?;
        Ok(player_view(w.player(&id).expect("acted")))
    })
    .await
}

#[server]
pub async fn decide(
    id: String,
    situation: String,
    choice: usize,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| {
        w.choose(&id, &situation, choice)?;
        Ok(player_view(w.player(&id).expect("chose")))
    })
    .await
}

/// Goes after one named corner with Force, Pay or Talk.
#[server]
pub async fn take_corner(
    id: String,
    corner: String,
    approach: String,
) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let approach =
        engine::Approach::parse(&approach).ok_or_else(|| ServerFnError::new("unknown approach"))?;
    play(&id, |w| {
        w.take_corner(&id, &corner, approach)?;
        Ok(player_view(w.player(&id).expect("took")))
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
        Ok(player_view(w.player(&id).expect("spent")))
    })
    .await
}

const IMPORT_MAP: &str = r#"{"imports":{"three":"/vendor/three/three.module.min.js","three/addons/":"/vendor/three/addons/"}}"#;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
                <script type="importmap" inner_html=IMPORT_MAP></script>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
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
        <Stylesheet id="leptos" href="/pkg/corner-to-coast.css"/>
        <Title text="Corner to Coast · The Daily Ledger"/>
        <Router>
            <Routes fallback=|| "Page not found.">
                <Route path=path!("") view=game::GameScreen/>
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
pub async fn claim_shift(id: String) -> Result<PlayerView, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let day = engine::real_day(now.unwrap_or_default().as_secs());
    play(&id, |w| {
        w.claim_shift(&id, day)?;
        Ok(player_view(w.player(&id).expect("claimed")))
    })
    .await
}

#[server]
pub async fn shift_preview(id: String) -> Result<engine::ShiftPreview, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let day = engine::real_day(now.unwrap_or_default().as_secs());
    saves()?
        .read(&id, |w| w.player(&id).map(|p| p.shift_preview(day)))
        .await
        .map_err(ServerFnError::new)?
        .flatten()
        .ok_or_else(|| ServerFnError::new(engine::GameError::UnknownPlayer.to_string()))
}

#[server]
pub async fn recap(id: String) -> Result<engine::Recap, ServerFnError> {
    let id = auth::ssr::player_id(id).await?;
    play(&id, |w| w.recap(&id)).await
}

/// `board` is Rep, Cash or Corners; an empty `city` ranks the whole country.
#[server]
pub async fn leaderboard(
    id: String,
    board: String,
    city: String,
) -> Result<engine::Leaderboard, ServerFnError> {
    let board = engine::Board::parse(&board).ok_or_else(|| ServerFnError::new("unknown board"))?;
    let city = Some(city.as_str()).filter(|c| !c.is_empty());
    let id = auth::ssr::player_id(id).await?;
    let saves = saves()?;
    let mine = saves
        .read(&id, |w| w.leaderboard(board, city, Some(id.as_str()), 20))
        .await
        .map_err(ServerFnError::new)?;
    Ok(mine.unwrap_or_else(|| saves.lobby().leaderboard(board, city, None, 20)))
}
