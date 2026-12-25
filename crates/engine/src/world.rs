use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Difficulty;
use crate::hood::Approach;
use crate::identity::Identity;
use crate::play::{Opening, Played};
use crate::player::{Act, Entry, GameError, Player};
use crate::progress::{Recap, ShiftPreview};
use crate::rng::{Rng, fnv};
use crate::turf::{Intent, WorldEvent};

/// Player-facing text in every supported language.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Text {
    pub en: String,
    pub fr: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Personality {
    Diplomat,
    Merchant,
    Paranoid,
    Expansionist,
    Schemer,
    Flashy,
    Patient,
    Opportunist,
    Defensive,
    Banker,
    Chaotic,
    Isolationist,
    TollKeeper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pattern {
    Solid,
    Lines,
    Dots,
    Cross,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Power {
    pub id: String,
    pub name: Text,
    pub boss: String,
    pub style: Text,
    pub personality: Personality,
    pub ink: String,
    pub pattern: Pattern,
    pub home_states: Vec<String>,
    #[serde(default)]
    pub cash: i64,
}

/// A ceiling on sign-ups, so a flood of fake joins cannot exhaust memory or storage.
pub const MAX_PLAYERS: usize = 50_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct City {
    pub id: String,
    pub name: String,
    pub state: String,
    pub lat: f64,
    pub lon: f64,
    pub owner: String,
    /// Weekly take, split across the week's ticks.
    pub income: i64,
    #[serde(default)]
    pub heat: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    Heat { city: String, amount: i16 },
    Cash { power: String, amount: i64 },
}

/// A consequence waiting for its tick: what you did weeks ago, coming due.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Consequence {
    pub due: u64,
    pub effect: Effect,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub tick: u64,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub tick: u64,
    pub powers: Vec<Power>,
    pub cities: Vec<City>,
    #[serde(default)]
    pub scheduled: Vec<Consequence>,
    #[serde(default)]
    pub ledger: Vec<LedgerEntry>,
    #[serde(default)]
    pub players: Vec<Player>,
    #[serde(default)]
    pub intents: Vec<Intent>,
    #[serde(default)]
    pub news: Vec<WorldEvent>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TickReport {
    pub tick: u64,
    pub consequences_fired: usize,
    pub news: Vec<WorldEvent>,
}

#[derive(Debug)]
pub enum DataError {
    Parse(ron::error::SpannedError),
    UnknownOwner { city: String, owner: String },
}

impl std::fmt::Display for DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataError::Parse(e) => write!(f, "data file: {e}"),
            DataError::UnknownOwner { city, owner } => {
                write!(f, "city {city} is owned by unknown power {owner}")
            }
        }
    }
}

impl std::error::Error for DataError {}

impl World {
    pub fn from_data(seed: u64, powers_ron: &str, cities_ron: &str) -> Result<World, DataError> {
        let powers: Vec<Power> = ron::from_str(powers_ron).map_err(DataError::Parse)?;
        let cities: Vec<City> = ron::from_str(cities_ron).map_err(DataError::Parse)?;
        if let Some(c) = cities
            .iter()
            .find(|c| !powers.iter().any(|p| p.id == c.owner))
        {
            return Err(DataError::UnknownOwner {
                city: c.id.clone(),
                owner: c.owner.clone(),
            });
        }
        Ok(World {
            seed,
            tick: 0,
            powers,
            cities,
            scheduled: Vec::new(),
            ledger: Vec::new(),
            players: Vec::new(),
            intents: Vec::new(),
            news: Vec::new(),
        })
    }

    pub fn power(&self, id: &str) -> Option<&Power> {
        self.powers.iter().find(|p| p.id == id)
    }

    pub fn tick(&mut self) -> TickReport {
        self.tick += 1;
        let mut rng = Rng::for_tick(self.seed, self.tick);
        let index: HashMap<String, usize> = self
            .powers
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.clone(), i))
            .collect();

        for city in &mut self.cities {
            if city.owner == crate::YOU {
                // The player's cities pay the player, week by week (see `empire`).
                if self.tick.is_multiple_of(6) {
                    city.heat = city.heat.saturating_sub(1);
                }
                continue;
            }
            let base = city.income / crate::calendar::TICKS_PER_WEEK as i64;
            let take = base + rng.range(-base / 10, base / 10);
            if let Some(&i) = index.get(&city.owner) {
                self.powers[i].cash += take;
            }
            if self.tick.is_multiple_of(6) {
                city.heat = city.heat.saturating_sub(1);
            }
        }

        let now = self.tick;
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.scheduled)
            .into_iter()
            .partition(|c| c.due <= now);
        self.scheduled = later;
        let fired = due.len();
        for c in due {
            self.apply(&c.effect, &index);
            self.ledger.push(LedgerEntry {
                tick: now,
                note: c.note,
            });
        }

        let news = self.resolve_moves(now, &mut rng);
        self.plan_moves(now, &mut rng);

        self.meet_foes();
        self.runs_tick();
        for p in &mut self.players {
            p.tick(now, &mut rng);
        }
        let beds = self.beds();
        self.empire_week();
        self.crews_rest(&beds);

        TickReport {
            tick: now,
            consequences_fired: fired,
            news,
        }
    }

    /// Gives the character saved under `old` to `new`, unless `new` already has one.
    pub fn claim(&mut self, old: &str, new: &str) -> bool {
        if old == new || self.player(new).is_some() || !crate::player::valid_id(new) {
            return false;
        }
        match self.players.iter_mut().find(|p| p.id == old) {
            Some(p) => {
                p.id = new.to_owned();
                true
            }
            None => false,
        }
    }

    pub fn player(&self, id: &str) -> Option<&Player> {
        self.players.iter().find(|p| p.id == id)
    }

    pub(crate) fn player_mut(&mut self, id: &str) -> Result<&mut Player, GameError> {
        self.players
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or(GameError::UnknownPlayer)
    }

    /// Puts a newcomer on a corner in `city`; joining again with the same id returns the existing player.
    pub fn join(
        &mut self,
        id: &str,
        name: &str,
        nickname: &str,
        city: &str,
    ) -> Result<&Player, GameError> {
        self.enter(id, name, nickname, city, None, Difficulty::default())
    }

    /// Joins with a chosen identity and difficulty. A player who already exists is returned unchanged.
    pub fn join_as(
        &mut self,
        id: &str,
        name: &str,
        nickname: &str,
        city: &str,
        identity: Identity,
        difficulty: Difficulty,
    ) -> Result<&Player, GameError> {
        self.enter(id, name, nickname, city, Some(identity), difficulty)
    }

    fn enter(
        &mut self,
        id: &str,
        name: &str,
        nickname: &str,
        city: &str,
        identity: Option<Identity>,
        difficulty: Difficulty,
    ) -> Result<&Player, GameError> {
        if let Some(i) = self.players.iter().position(|p| p.id == id) {
            return Ok(&self.players[i]);
        }
        let (name, nickname) = (name.trim(), nickname.trim());
        let valid = |s: &str, min: usize| (min..=24).contains(&s.chars().count());
        if !crate::player::valid_id(id) || !valid(name, 1) || !valid(nickname, 0) {
            return Err(GameError::BadName);
        }
        if self.players.len() >= MAX_PLAYERS {
            return Err(GameError::WorldFull);
        }
        if !self.cities.iter().any(|c| c.id == city) {
            return Err(GameError::UnknownCity);
        }
        let mut p = Player::new(
            id.into(),
            name.into(),
            nickname.into(),
            city.into(),
            self.tick,
        );
        p.difficulty = difficulty;
        if let Some(identity) = identity {
            p.set_identity(identity);
        }
        p.ensure_hood();
        p.luck_seed = self.seed;
        p.path.ladder = crate::powers::LADDER;
        // The first week and year count from here, not from the first turn's end.
        p.open_week(self.tick);
        p.start_life(self.tick);
        if let Some(gang) = self.neighbour(city, "") {
            p.meet_foe(&gang);
        }
        p.mark_seen(self.tick);
        self.players.push(p);
        Ok(self.players.last().expect("just pushed"))
    }

    /// What stops this player acting now: the campaign is over, they are inside, or (for
    /// anything but resting) their Health is under 25.
    pub(crate) fn can_act(&self, id: &str, resting: bool) -> Result<(), GameError> {
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        if let Some(e) = p.blocked() {
            return Err(e);
        }
        if !resting && p.life.health < crate::campaign::HURT_HEALTH {
            return Err(GameError::TooHurt);
        }
        Ok(())
    }

    pub fn act(&mut self, id: &str, act: Act) -> Result<Entry, GameError> {
        self.can_act(id, act == Act::LayLow)?;
        let (seed, tick) = (self.seed, self.tick);
        let p = self.player_mut(id)?;
        let mut rng = Rng::for_tick(seed ^ fnv(id), tick.wrapping_mul(1_000) + p.actions);
        let entry = p.act(tick, &mut rng, act)?;
        p.mark_seen(tick);
        Ok(entry)
    }

    /// Goes after a named corner of the neighbourhood with the chosen approach.
    /// `crew` names who goes to a gang's place, `|` between them; empty for a sensible team.
    pub fn take_corner_with(
        &mut self,
        id: &str,
        corner: &str,
        approach: Approach,
        crew: &str,
    ) -> Result<Entry, GameError> {
        self.can_act(id, false)?;
        if crate::street::parse_spot(corner).is_some() {
            return self.hit_spot(id, corner, approach, crew, None);
        }
        let (seed, tick) = (self.seed, self.tick);
        let p = self.player_mut(id)?;
        let mut rng = Rng::for_tick(seed ^ fnv(id), tick.wrapping_mul(1_000) + p.actions);
        let entry = p.take(tick, &mut rng, corner, approach)?;
        p.mark_seen(tick);
        Ok(entry)
    }

    /// Deals the short game of an action. Nothing changes and nothing is spent until it is played;
    /// `None` means there is nothing to play and `act` or `take_corner` has the answer.
    pub fn play_open_with(
        &self,
        id: &str,
        act: Act,
        corner: &str,
        approach: Approach,
        crew: &str,
    ) -> Result<Option<Opening>, GameError> {
        self.can_act(id, act == Act::LayLow)?;
        if crate::street::parse_spot(corner).is_some() {
            return self.street_open(id, corner, approach, crew);
        }
        if let Some(card) = crate::law::parse_case(corner) {
            return self.break_in_open(id, card);
        }
        if let Some(target) = crate::stakeout::parse_watch(corner) {
            return self.watch_open(id, target);
        }
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        p.play_open(self.seed ^ fnv(id), self.tick, act, corner, approach)
    }

    /// Pays out a game dealt by `play_open`.
    pub fn play_act_with(
        &mut self,
        id: &str,
        act: Act,
        corner: &str,
        approach: Approach,
        crew: &str,
        played: &Played,
    ) -> Result<Entry, GameError> {
        self.can_act(id, act == Act::LayLow)?;
        if crate::street::parse_spot(corner).is_some() {
            return self.hit_spot(id, corner, approach, crew, Some(played));
        }
        if let Some(card) = crate::law::parse_case(corner) {
            return self.break_in(id, card, played);
        }
        if let Some(target) = crate::stakeout::parse_watch(corner) {
            return self.watch(id, target, played);
        }
        let (luck, tick) = (self.seed ^ fnv(id), self.tick);
        let p = self.player_mut(id)?;
        let mut rng = Rng::for_tick(luck, tick.wrapping_mul(1_000) + p.actions);
        let entry = p.play_act(luck, tick, &mut rng, act, corner, approach, played)?;
        p.mark_seen(tick);
        Ok(entry)
    }

    /// Ends the player's day: a banked night for a full crew in the morning.
    pub fn end_day(&mut self, id: &str) -> Result<Entry, GameError> {
        self.can_act(id, true)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let entry = p.end_day(tick)?;
        p.mark_seen(tick);
        Ok(entry)
    }

    /// Ends the player's week: the rest of it plays out at once (rivals move, the Law works, the
    /// take comes in, the paper closes) and a fresh week starts with full energy. Time only moves
    /// when the player says so. Energy left over is handed on, up to `CARRY_MAX`. The week's end
    /// also ages the life: birthdays, prison time, stage offers, and an heir if the life ended. In the last chapter a turn is a whole year: this
    /// does what `end_year` does. Works in prison; refused once the campaign is over.
    pub fn end_week(&mut self, id: &str) -> Result<Entry, GameError> {
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        if p.campaign_over() {
            return Err(GameError::CampaignOver);
        }
        if p.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        if p.threat_at_door() {
            return Err(GameError::AnswerFirst);
        }
        if p.life.stage == crate::Stage::LastChapter {
            return self.end_year(id);
        }
        let (kept, life) = (p.kept_energy(), p.life.generation);
        self.play_week(id)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        p.hustle = p.hustle_max();
        // Neither a cell nor an heir's first day has any momentum.
        if !p.in_prison() && p.life.generation == life {
            p.hustle += kept;
        }
        // The last edition, or the heir's first page, is the last word of its week.
        if p.campaign_over() || p.life.succession.as_ref().is_some_and(|s| s.tick == tick) {
            return Ok(p.ledger.last().cloned().expect("just written"));
        }
        let text = crate::player::tx(
            "A new week. The crew is on the stoop at dawn, rested and ready.",
            "Nouvelle semaine. L'équipe est sur le perron à l'aube, reposée et prête.",
        );
        let text = p.says(&text);
        p.note(tick, text, crate::Tone::Plain);
        Ok(p.ledger.last().cloned().expect("just written"))
    }

    /// Spends cash on a corner, the crew or the Law.
    pub fn spend(
        &mut self,
        id: &str,
        what: crate::money::Spend,
        corner: &str,
    ) -> Result<Entry, GameError> {
        self.can_act(id, true)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let entry = p.spend(tick, what, corner)?;
        p.mark_seen(tick);
        Ok(entry)
    }

    /// Brings older saves up to date: every player gets their named corners, and a scene that has
    /// left the story since is let go, or the save would wait for its answer for good.
    pub fn upgrade(&mut self) {
        self.meet_foes();
        let tick = self.tick;
        for p in &mut self.players {
            p.ensure_hood();
            p.new_ladder();
            p.close_goals(tick, true);
            if p.situation
                .as_deref()
                .is_some_and(|s| crate::situation(s).is_none())
            {
                p.situation = None;
            }
        }
    }

    pub fn choose(&mut self, id: &str, situation: &str, choice: usize) -> Result<Entry, GameError> {
        self.answer(id, situation, choice, None)
    }

    fn answer(
        &mut self,
        id: &str,
        card: &str,
        choice: usize,
        played: Option<&crate::Played>,
    ) -> Result<Entry, GameError> {
        let (tick, luck) = (self.tick, self.seed);
        let p = self.player_mut(id)?;
        let entry = p.choose(tick, luck, card, choice, played)?;
        p.mark_seen(tick);
        // A choice can end a life: the heir takes over, or the campaign ends.
        self.settle(id)?;
        Ok(entry)
    }

    /// Deals the game of a choice that is played by hand; `None` when it is only read.
    pub fn scene_open(
        &self,
        id: &str,
        card: &str,
        choice: usize,
    ) -> Result<Option<crate::Opening>, GameError> {
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        p.scene_open(self.seed, self.tick, card, choice)
    }

    /// Answers a card with the result of the game it was played with.
    pub fn choose_played(
        &mut self,
        id: &str,
        card: &str,
        choice: usize,
        played: &crate::Played,
    ) -> Result<Entry, GameError> {
        self.answer(id, card, choice, Some(played))
    }

    /// Names the player's gang and gives it a colour.
    pub fn name_gang(&mut self, id: &str, name: &str, color: &str) -> Result<(), GameError> {
        self.player_mut(id)?.name_gang(name, color)
    }

    /// The daily shift; `day` is the real calendar day, supplied by the server.
    pub fn claim_shift(&mut self, id: &str, day: u32) -> Result<ShiftPreview, GameError> {
        self.can_act(id, true)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let shift = p.claim_shift(tick, day)?;
        p.mark_seen(tick);
        Ok(shift)
    }

    /// What changed since the player last looked, then marks everything as seen.
    pub fn recap(&mut self, id: &str) -> Result<Recap, GameError> {
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let recap = p.recap(tick);
        p.mark_seen(tick);
        Ok(recap)
    }

    /// Replays every tick missed while the server was down, capped so a long outage can't stall startup.
    pub fn catch_up(&mut self, missed: u64) -> u64 {
        let n = missed.min(crate::calendar::TICKS_PER_WEEK * 26);
        for _ in 0..n {
            self.tick();
        }
        n
    }

    pub fn schedule(&mut self, in_ticks: u64, effect: Effect, note: impl Into<String>) {
        self.scheduled.push(Consequence {
            due: self.tick + in_ticks,
            effect,
            note: note.into(),
        });
    }

    fn apply(&mut self, effect: &Effect, index: &HashMap<String, usize>) {
        match effect {
            Effect::Heat { city, amount } => {
                if let Some(c) = self.cities.iter_mut().find(|c| &c.id == city) {
                    c.heat = (c.heat as i16 + amount).clamp(0, 100) as u8;
                }
            }
            Effect::Cash { power, amount } => {
                if let Some(&i) = index.get(power) {
                    self.powers[i].cash += amount;
                }
            }
        }
    }

    /// The power that colors a state: whoever owns most of its cities, else the state's home power.
    pub fn state_owner(&self, state: &str) -> Option<&Power> {
        state_owner(&self.powers, &self.cities, state)
    }
}

/// The power that colors a state: whoever owns most of its cities, else the state's home power.
pub fn state_owner<'a>(powers: &'a [Power], cities: &[City], state: &str) -> Option<&'a Power> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for c in cities.iter().filter(|c| c.state == state) {
        *counts.entry(c.owner.as_str()).or_default() += 1;
    }
    let home = powers
        .iter()
        .find(|p| p.home_states.iter().any(|s| s == state));
    let Some(max) = counts.values().copied().max() else {
        return home;
    };
    if let Some(h) = home.filter(|h| counts.get(h.id.as_str()) == Some(&max)) {
        return Some(h);
    }
    let mut leaders: Vec<&str> = counts
        .iter()
        .filter(|(_, n)| **n == max)
        .map(|(id, _)| *id)
        .collect();
    leaders.sort();
    powers.iter().find(|p| p.id == leaders[0])
}

#[cfg(test)]
mod week_tests {
    use crate::calendar::TICKS_PER_WEEK;

    fn world_with_rosa() -> super::World {
        let mut w = crate::starting_world(7).expect("data files are valid");
        let city = w.cities[0].id.clone();
        w.join("p-week-test", "Rosa", "", &city).expect("joins");
        w
    }

    #[test]
    fn ending_the_week_plays_it_out_and_refills_energy() {
        let mut w = world_with_rosa();
        w.players[0].situation = None;
        for _ in 0..5 {
            w.tick();
        }
        // All spent: what is left over would be carried on top.
        w.players[0].hustle = 0;
        w.end_week("p-week-test").unwrap();
        assert_eq!(w.tick, TICKS_PER_WEEK);
        assert_eq!(w.players[0].hustle, w.players[0].hustle_max());
        w.players[0].situation = None;
        w.end_week("p-week-test").unwrap();
        assert_eq!(w.tick, 2 * TICKS_PER_WEEK);
    }

    #[test]
    fn the_first_night_comes_before_the_first_week_ends() {
        let mut w = world_with_rosa();
        if w.players[0].in_first_night() {
            assert!(w.end_week("p-week-test").is_err());
            assert_eq!(w.tick, 0);
        }
    }
}
