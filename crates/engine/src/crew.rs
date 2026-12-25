//! The people of the crew: what they are good at, how good they got, and what a hit does to them.
//!
//! At most three go on a hit. Every head helps, the right one for the place helps more, and a good
//! one more again. Who wins with the player learns; who goes in and loses can be hurt or arrested;
//! who always stays home stops believing in it.

use serde::{Deserialize, Serialize};

use crate::calendar::{TICKS_PER_WEEK, date_at};
use crate::empire::Reason;
use crate::hood::Approach;
use crate::play::{FACES, Opening, Played, WOMEN};
use crate::player::{Act, CrewMember, Entry, GameError, Player, Tone, Trait, tx};
use crate::progress::EventKind;
use crate::rng::Rng;
use crate::street::{Door, Trade};
use crate::world::{Text, World};

/// The most people who go on a hit.
pub const TEAM: usize = 3;
/// Percent chance that a lost break-in puts one of them in a hospital bed, or in a cell.
pub const TEAM_HURT: i64 = 30;
pub const TEAM_JAIL: i64 = 20;
/// Percent chance that somebody still weak who is hurt again never comes back.
pub const TEAM_GONE: i64 = 50;

/// What each of the team adds to a break-in, before anything else.
const HAND: i64 = 6;
/// What knowing this kind of place adds.
const KNOWS: i64 = 6;
/// What each level adds to a break-in, and to a talk.
const LEVEL: i64 = 2;
const LEVEL_TALK: i64 = 3;
const TALKER: i64 = 8;
/// Under this loyalty, a member drags their feet.
const SHAKY: u8 = 35;
/// Winning together takes loyalty this far, a week at a time. Past it, trust has to be earned.
const TRUST: u8 = 70;
/// Good weeks behind each level.
const WINS: [u8; 3] = [4, 15, 45];
/// Weeks somebody stays weak after a bad week, unless a doctor sees them.
const SORE_WEEKS: u8 = 3;
/// Hits missed in a row before somebody minds, and what it costs.
const LEFT_BEHIND: u8 = 5;
/// The name a legend gives the player.
const LEGEND_REP: u32 = 50;
const BAIL_COST: i64 = 250;
const BAIL_LEVEL: i64 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Level {
    Rookie,
    Solid,
    Sharp,
    Legend,
}

impl Level {
    pub fn name(self) -> Text {
        match self {
            Level::Rookie => tx("Rookie", "Bleu"),
            Level::Solid => tx("Solid", "Solide"),
            Level::Sharp => tx("Sharp", "Pointure"),
            Level::Legend => tx("Legend", "Légende"),
        }
    }

    /// The end of "Dee is ...".
    fn is(self) -> Text {
        match self {
            Level::Rookie => tx("is new to this", "débute"),
            Level::Solid => tx("is solid", "est solide"),
            Level::Sharp => tx("is one of the best", "est une pointure"),
            Level::Legend => tx("is a legend", "est une légende"),
        }
    }
}

/// Why somebody is not at their best.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Down {
    /// Weeks left in a cell.
    Jail(u8),
    Hurt,
    /// Driving a load to another city.
    Road,
    /// Up again, but still weak: hurt once more, they may never come back.
    Weak,
}

/// The two kinds of people who know their way around a place. `None` is the boss's room.
fn knowers(place: Option<Trade>) -> [Trait; 2] {
    match place {
        Some(Trade::Bar) => [Trait::Hothead, Trait::Loyal],
        Some(Trade::Garage) => [Trait::Driver, Trait::Careful],
        Some(Trade::Numbers) => [Trait::Smart, Trait::Greedy],
        Some(Trade::Docks) => [Trait::Driver, Trait::Muscle],
        Some(Trade::Gym) => [Trait::Muscle, Trait::Hothead],
        Some(Trade::Pawn) => [Trait::Greedy, Trait::Careful],
        Some(Trade::Wash) => [Trait::Careful, Trait::Smart],
        Some(Trade::Club) => [Trait::Smart, Trait::Loyal],
        None => [Trait::Muscle, Trait::Loyal],
    }
}

/// The end of "Dee knows ...".
fn knows_what(place: Option<Trade>) -> Text {
    match place {
        Some(Trade::Bar) => tx("knows bars", "connaît les bars"),
        Some(Trade::Garage) => tx("knows garages", "connaît les garages"),
        Some(Trade::Numbers) => tx("knows betting rooms", "connaît les salles de paris"),
        Some(Trade::Docks) => tx("knows the docks", "connaît les quais"),
        Some(Trade::Gym) => tx("knows boxing gyms", "connaît les salles de boxe"),
        Some(Trade::Pawn) => tx("knows pawnshops", "connaît les prêteurs sur gages"),
        Some(Trade::Wash) => tx("knows laundries", "connaît les blanchisseries"),
        Some(Trade::Club) => tx("knows nightclubs", "connaît les boîtes de nuit"),
        None => tx("fears no boss", "ne craint aucun boss"),
    }
}

impl CrewMember {
    pub fn new(name: impl Into<String>, trait_: Trait, loyalty: u8) -> CrewMember {
        CrewMember {
            name: name.into(),
            trait_,
            loyalty,
            hurt: false,
            face: String::new(),
            wins: 0,
            away: 0,
            weak: 0,
            busy: false,
            road: false,
            home: 0,
            last: None,
        }
    }

    pub fn first_name(&self) -> &str {
        self.name.split(' ').next().unwrap_or(&self.name)
    }

    pub fn level(&self) -> Level {
        match WINS.iter().filter(|w| self.wins >= **w).count() {
            0 => Level::Rookie,
            1 => Level::Solid,
            2 => Level::Sharp,
            _ => Level::Legend,
        }
    }

    /// Here and on their feet.
    pub fn up(&self) -> bool {
        !self.hurt && self.away == 0 && !self.road
    }

    /// Free to fight for a city this week: nobody is in two places at once.
    pub fn fights(&self) -> bool {
        self.up() && !self.busy
    }

    pub fn down(&self) -> Option<Down> {
        match (self.away, self.hurt, self.weak) {
            (0, false, _) if self.road => Some(Down::Road),
            (0, false, 0) => None,
            (0, false, _) => Some(Down::Weak),
            (0, true, _) => Some(Down::Hurt),
            (n, _, _) => Some(Down::Jail(n)),
        }
    }

    pub fn knows(&self, place: Option<Trade>) -> bool {
        knowers(place).contains(&self.trait_)
    }

    /// What this one brings through the door, past being there.
    fn force(&self, place: Option<Trade>) -> i64 {
        LEVEL * self.level() as i64 + if self.knows(place) { KNOWS } else { 0 }
            - if self.loyalty < SHAKY { KNOWS } else { 0 }
    }

    /// What this one brings to a talk.
    fn talk(&self, place: Option<Trade>) -> i64 {
        let smart = self.trait_ == Trait::Smart;
        LEVEL_TALK * self.level() as i64
            + if smart { TALKER } else { 0 }
            + if self.knows(place) { KNOWS } else { 0 }
    }

    /// One more good week. `true` when it makes them a level better.
    pub(crate) fn learn(&mut self, weeks: u8) -> bool {
        let was = self.level();
        self.wins = self.wins.saturating_add(weeks);
        self.level() > was
    }

    fn did(&mut self, tick: u64, en: &str, fr: &str) {
        let year = date_at(tick).year;
        self.last = Some(tx(format!("{en}, {year}"), format!("{fr}, {year}")));
    }

    /// A city fell with this one in charge.
    pub(crate) fn led(&mut self, tick: u64, city: &str) {
        self.learn(2);
        self.did(
            tick,
            &format!("took {city} for you"),
            &format!("a pris {city} pour toi"),
        );
    }
}

/// What a team adds to the chance, and the reasons worth a word, the strongest first.
pub(crate) fn team_part(
    team: &[&CrewMember],
    approach: Approach,
    place: Option<Trade>,
) -> (i64, Vec<Reason>) {
    let mut why = Vec::new();
    let mut say = |m: &CrewMember, what: Text, n: i64| {
        let who = m.first_name();
        why.push(Reason {
            name: tx(format!("{who} {}", what.en), format!("{who} {}", what.fr)),
            n,
        });
    };
    let part = match approach {
        Approach::Pay => 0,
        // One voice does the talking: the best one there.
        Approach::Talk => match team.iter().max_by_key(|m| m.talk(place)) {
            Some(m) => {
                let level = LEVEL_TALK * m.level() as i64;
                if m.trait_ == Trait::Smart {
                    say(m, tx("knows how to talk", "sait parler"), TALKER);
                }
                if m.knows(place) {
                    say(m, knows_what(place), KNOWS);
                }
                if level > 0 {
                    say(m, m.level().is(), level);
                }
                m.talk(place)
            }
            None => 0,
        },
        Approach::Force => {
            for m in team {
                let level = LEVEL * m.level() as i64;
                if m.knows(place) {
                    say(m, knows_what(place), KNOWS);
                }
                if level > 0 {
                    say(m, m.level().is(), level);
                }
                if m.loyalty < SHAKY {
                    say(
                        m,
                        tx("does not trust you", "ne te fait pas confiance"),
                        -KNOWS,
                    );
                }
            }
            let short = TEAM.saturating_sub(team.len()) as i64;
            if short > 0 {
                let n = team.len();
                why.push(Reason {
                    name: match n {
                        0 => tx("Nobody with you", "Personne avec toi"),
                        1 => tx("Only one with you", "Une seule personne avec toi"),
                        _ => tx("Only two with you", "Deux personnes seulement avec toi"),
                    },
                    n: -HAND * short,
                });
            }
            team.iter().map(|m| HAND + m.force(place)).sum()
        }
    };
    why.sort_by_key(|r| std::cmp::Reverse(r.n.abs()));
    (part, why)
}

impl Player {
    /// The chance in a hundred that a failed job hurts one of those who went.
    pub fn team_hurt(&self) -> i64 {
        self.sway("walk", TEAM_HURT)
    }

    /// A sensible team for a place: the three who bring the most, never somebody still weak.
    pub fn team_for(&self, approach: Approach, place: Option<Trade>) -> Vec<&CrewMember> {
        let mut all: Vec<&CrewMember> =
            (self.crew.iter().filter(|m| m.up() && m.weak == 0)).collect();
        all.sort_by_key(|m| {
            let brings = match approach {
                Approach::Talk => m.talk(place),
                _ => m.force(place),
            };
            // Between equals, the one who has waited longest goes.
            (std::cmp::Reverse(brings), std::cmp::Reverse(m.home))
        });
        all.truncate(TEAM);
        all
    }

    /// Reads the names the page sent, `|` between them. Nothing means a sensible team.
    pub(crate) fn read_team(
        &self,
        names: &str,
        approach: Approach,
        place: Option<Trade>,
    ) -> Result<Vec<&CrewMember>, GameError> {
        if names.is_empty() {
            return Ok(self.team_for(approach, place));
        }
        let mut team: Vec<&CrewMember> = Vec::with_capacity(TEAM);
        for name in names.split('|') {
            let m = (self.crew.iter())
                .find(|m| m.name == name && m.up())
                .ok_or(GameError::CannotTake)?;
            if team.len() == TEAM || team.iter().any(|x| x.name == m.name) {
                return Err(GameError::CannotTake);
            }
            team.push(m);
        }
        Ok(team)
    }

    /// They went. The others stayed home, and the ones who always do start to mind.
    pub(crate) fn team_went(&mut self, team: &[String]) {
        for m in self.crew.iter_mut().filter(|m| m.up()) {
            if team.contains(&m.name) {
                m.busy = true;
                m.home = 0;
                continue;
            }
            m.home += 1;
            if m.home >= LEFT_BEHIND {
                m.home = 0;
                if m.loyalty > SHAKY {
                    m.loyalty = (m.loyalty - 3).max(SHAKY);
                }
            }
        }
    }

    /// It worked. One good week teaches one thing, however many doors were opened in it.
    pub(crate) fn team_won(&mut self, tick: u64, team: &[String], door: &Door, place: &Text) {
        let mut better = Vec::new();
        for m in self.crew.iter_mut().filter(|m| team.contains(&m.name)) {
            let (en, fr) = match door {
                Door::Rob => ("robbed", "a braqué"),
                _ => ("took", "a pris"),
            };
            m.did(
                tick,
                &format!("{en} {} with you", place.en),
                &format!("{fr} {} avec toi", place.fr),
            );
            if !m.busy {
                m.loyalty = m.loyalty.max((m.loyalty + 1).min(TRUST));
                if m.learn(1) {
                    better.push((m.name.clone(), m.level()));
                }
            }
        }
        self.team_went(team);
        for (who, level) in better {
            let is = level.is();
            let text = tx(
                format!("{who} {} now. The street has noticed.", is.en),
                format!("Maintenant, {who} {}. La rue l'a remarqué.", is.fr),
            );
            self.note(tick, text, Tone::Good);
            if level == Level::Legend {
                self.event(
                    tick,
                    EventKind::GoalDone {
                        name: tx(
                            format!("{who} is a legend"),
                            format!("{who} est une légende"),
                        ),
                        reward: tx(
                            "There are not many. Bring them home every time.",
                            "Il n'y en a pas beaucoup. Ramène cette personne à la maison à chaque fois.",
                        ),
                        rep: LEGEND_REP,
                    },
                );
                self.gain_rep(tick, LEGEND_REP);
            }
        }
    }

    /// It went wrong at the door: one of them may pay for it. Says who, and how.
    pub(crate) fn team_lost(
        &mut self,
        tick: u64,
        rng: &mut Rng,
        team: &[String],
        place: &Text,
    ) -> Text {
        self.team_went(team);
        let hurt = self.team_hurt();
        let roll = rng.range(1, 100);
        let there: Vec<usize> = (0..self.crew.len())
            .filter(|i| team.contains(&self.crew[*i].name))
            .collect();
        if there.is_empty() || roll > hurt + TEAM_JAIL {
            return Text::default();
        }
        let i = there[rng.range(0, there.len() as i64 - 1) as usize];
        let m = &mut self.crew[i];
        let who = m.name.clone();
        if roll > hurt {
            let weeks = rng.range(3, 6);
            m.away = weeks as u8;
            m.did(
                tick,
                &format!("got arrested at {}", place.en),
                &format!("s'est fait prendre : {}", place.fr),
            );
            return tx(
                format!(" The police pick up {who}: {weeks} weeks in a cell, or bail."),
                format!(" La police embarque {who} : {weeks} semaines en cellule, ou une caution."),
            );
        }
        if m.weak > 0 && rng.range(1, 100) <= TEAM_GONE {
            self.crew.remove(i);
            return tx(
                format!(" {who} was still weak. This time, nobody comes back from the hospital."),
                format!(
                    " {who} tenait à peine debout. Cette fois, personne ne revient de l'hôpital."
                ),
            );
        }
        m.hurt = true;
        m.loyalty = m.loyalty.saturating_sub(10);
        m.did(
            tick,
            &format!("got hurt at {}", place.en),
            &format!("a pris un mauvais coup : {}", place.fr),
        );
        tx(
            format!(" {who} is hurt."),
            format!(" {who} est à l'hôpital."),
        )
    }

    /// What it costs to get everybody out of their cell; `None` when nobody is inside.
    pub fn bail_cost(&self) -> Option<i64> {
        let sum = (self.crew.iter().filter(|m| m.away > 0))
            .map(|m| self.price(BAIL_COST + BAIL_LEVEL * m.level() as i64))
            .sum();
        (sum > 0).then_some(self.lawyer_bill(self.sway("badge", sum)))
    }

    pub(crate) fn pay_bail(&mut self, cost: i64) -> Text {
        let mut out = Vec::new();
        for m in self.crew.iter_mut().filter(|m| m.away > 0) {
            m.away = 0;
            m.loyalty = (m.loyalty + 10).min(100);
            out.push(m.name.clone());
        }
        let who = out.join(", ");
        tx(
            format!(
                "${cost} on the clerk's desk. {who}: out by the side door, and they know who paid."
            ),
            format!(
                "{cost} $ sur le bureau du greffier. {who} : dehors par la petite porte, et ça ne s'oublie pas."
            ),
        )
    }

    /// A portrait for somebody new: the one the crew uses least.
    pub(crate) fn new_face(&self, name: &str) -> String {
        let first = name.split(' ').next().unwrap_or_default();
        let woman = WOMEN.contains(&first);
        let used = |f: &str| self.crew.iter().filter(|m| m.face == f).count();
        (FACES.iter())
            .filter(|(f, w)| *w == woman && *f != self.identity.portrait)
            .min_by_key(|(f, _)| used(f))
            .map_or_else(String::new, |(f, _)| (*f).into())
    }

    fn crew_rests(&mut self, tick: u64, down: &[String]) {
        let mut back = Vec::new();
        // Out of town with the boss, they mend twice as fast.
        let extra = u8::from(self.gone.is_some());
        let couch = u8::from(self.owns("couch"));
        for m in &mut self.crew {
            m.busy = false;
            if m.hurt {
                // Hurt this very night: that bed is for next week.
                if down.contains(&m.name) {
                    m.hurt = false;
                    m.weak = SORE_WEEKS - extra - couch;
                }
            } else {
                m.weak = m.weak.saturating_sub(1 + extra);
            }
            if m.away > 0 {
                m.away -= 1;
                if m.away == 0 {
                    m.loyalty = m.loyalty.saturating_sub(5);
                    back.push(m.name.clone());
                }
            }
        }
        for who in back {
            let text = tx(
                format!("{who} is out. Nobody paid the bail, and they remember."),
                format!("{who} est dehors. Personne n'a payé la caution, et ça ne s'oublie pas."),
            );
            self.note(tick, text, Tone::Plain);
        }
    }
}

impl World {
    /// Who is in a hospital bed as the week ends, for each player: those are the ones it heals.
    pub(crate) fn beds(&self) -> Vec<Vec<String>> {
        let hurt = |p: &Player| {
            (p.crew.iter().filter(|m| m.hurt))
                .map(|m| m.name.clone())
                .collect()
        };
        self.players.iter().map(hurt).collect()
    }

    /// The end of a week for the crews, once the fights are over: beds and cells empty out.
    pub(crate) fn crews_rest(&mut self, beds: &[Vec<String>]) {
        let tick = self.tick;
        if !tick.is_multiple_of(TICKS_PER_WEEK) {
            return;
        }
        for (p, down) in self.players.iter_mut().zip(beds) {
            if !p.campaign_over() {
                p.crew_rests(tick, down);
            }
        }
    }

    // The same three calls with a sensible team, for everything that does not pick one.

    pub fn take_corner(
        &mut self,
        id: &str,
        corner: &str,
        approach: Approach,
    ) -> Result<Entry, GameError> {
        self.take_corner_with(id, corner, approach, "")
    }

    pub fn play_open(
        &self,
        id: &str,
        act: Act,
        corner: &str,
        approach: Approach,
    ) -> Result<Option<Opening>, GameError> {
        self.play_open_with(id, act, corner, approach, "")
    }

    pub fn play_act(
        &mut self,
        id: &str,
        act: Act,
        corner: &str,
        approach: Approach,
        played: &Played,
    ) -> Result<Entry, GameError> {
        self.play_act_with(id, act, corner, approach, "", played)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Stage;

    const ID: &str = "p-crew-0001";

    /// Cleveland's four places, with five people and a hit in reach.
    fn kid() -> World {
        let mut w = crate::starting_world(5).unwrap();
        w.join(ID, "Rosa Vance", "", "cleveland").unwrap();
        let p = &mut w.players[0];
        p.situation = None;
        p.life.stage = Stage::CornerKid;
        p.hustle = 6;
        p.cash = 5_000;
        p.crew = [
            ("Ox Pike", Trait::Muscle),
            ("Lulu Reyes", Trait::Driver),
            ("Dee Moss", Trait::Smart),
            ("Sal Kim", Trait::Greedy),
            ("Kiki Lyle", Trait::Careful),
        ]
        .map(|(n, t)| CrewMember::new(n, t, 60))
        .into();
        w
    }

    fn chance(w: &World, id: &str, a: Approach, names: &str) -> u8 {
        let p = &w.players[0];
        let team = p.read_team(names, a, crate::trade_of(id)).unwrap();
        w.table().street_odds_with(p, id, a, &team).unwrap().chance
    }

    #[test]
    fn the_best_team_depends_on_the_place() {
        let w = kid();
        let p = &w.players[0];
        let names = |t: Trade| -> Vec<&str> {
            (p.team_for(Approach::Force, Some(t)).iter())
                .map(|m| m.first_name())
                .collect()
        };
        assert_eq!(names(Trade::Garage)[..2], ["Lulu", "Kiki"]);
        assert_eq!(names(Trade::Numbers)[..2], ["Dee", "Sal"]);
        assert_eq!(names(Trade::Docks)[..2], ["Ox", "Lulu"]);
        // Every place has people who know it, and every kind of person has a place.
        for t in [
            Trait::Careful,
            Trait::Driver,
            Trait::Muscle,
            Trait::Hothead,
            Trait::Smart,
            Trait::Loyal,
            Trait::Greedy,
        ] {
            let all = "cleveland nyc newark buffalo philly";
            let known = (all.split(' '))
                .flat_map(crate::spots)
                .any(|s| CrewMember::new("X", t, 60).knows(Some(s.0)));
            assert!(known, "{t:?} is good for nothing");
        }
    }

    #[test]
    fn who_goes_moves_the_chance_and_says_why() {
        let mut w = kid();
        let id = "cleveland#0";
        let a = Approach::Force;
        let (one, three) = (
            chance(&w, id, a, "Ox Pike"),
            chance(&w, id, a, "Ox Pike|Dee Moss|Sal Kim"),
        );
        assert!(three >= one + 12, "{one} {three}");
        let best = chance(&w, id, a, "");
        assert!(best >= three);
        w.players[0].crew[0].wins = WINS[2];
        assert!(chance(&w, id, a, "Ox Pike") > one);
        let odds = w.table().street_odds(&w.players[0], id, a).unwrap();
        assert!((1..=3).contains(&odds.why.len()), "{:?}", odds.why);
    }

    #[test]
    fn a_made_up_team_is_refused() {
        let mut w = kid();
        let p = &mut w.players[0];
        p.crew[1].hurt = true;
        p.crew[2].away = 2;
        let read = |p: &Player, s: &str| p.read_team(s, Approach::Force, None).is_ok();
        assert!(read(p, "Ox Pike|Sal Kim"));
        for bad in ["Nobody", "Lulu Reyes", "Dee Moss", "Ox Pike|Ox Pike", "|"] {
            assert!(!read(p, bad), "{bad}");
        }
        p.crew[1].hurt = false;
        p.crew[2].away = 0;
        assert!(!read(p, "Ox Pike|Sal Kim|Lulu Reyes|Dee Moss"));
        let hit = w.take_corner_with(ID, "cleveland#0", Approach::Force, "Nobody");
        assert_eq!(hit.unwrap_err(), GameError::CannotTake);
        assert_eq!(w.players[0].hustle, 6, "nothing was spent");
    }

    #[test]
    fn winning_teaches_once_a_week_and_staying_home_costs() {
        let mut w = kid();
        let p = &mut w.players[0];
        let team = ["Ox Pike".to_string()];
        let place = tx("The Snowed Inn", "The Snowed Inn");
        p.team_won(100, &team, &Door::Take, &place);
        p.team_won(100, &team, &Door::Take, &place);
        assert_eq!((p.crew[0].wins, p.crew[0].loyalty), (1, 61));
        assert!(!p.crew[0].fights() && p.crew[1].fights());
        let last = p.crew[0].last.clone().unwrap();
        assert_eq!(last.en, "took The Snowed Inn with you, 1980");
        p.crew_rests(168, &[]);
        assert!(p.crew[0].fights());
        for _ in 0..LEFT_BEHIND {
            p.team_went(&team);
        }
        assert_eq!((p.crew[0].home, p.crew[1].loyalty), (0, 57));
        p.crew[0].wins = WINS[2] - 1;
        p.crew[0].busy = false;
        p.team_won(168, &team, &Door::Rob, &place);
        assert_eq!(p.crew[0].level(), Level::Legend);
        assert!(p.ledger.iter().any(|e| e.text.en.contains("is a legend")));
    }

    #[test]
    fn only_the_ones_who_went_pay_for_a_lost_hit() {
        let team = ["Ox Pike".to_string(), "Dee Moss".into()];
        let place = tx("Berth 9", "Berth 9");
        let (mut hurt, mut jail, mut gone) = (0, 0, 0);
        for n in 0..400 {
            let mut w = kid();
            let p = &mut w.players[0];
            p.crew[0].weak = 2;
            let mut rng = Rng::for_tick(9, n);
            p.team_lost(100, &mut rng, &team, &place);
            hurt += p.crew.iter().filter(|m| m.hurt).count();
            jail += p.crew.iter().filter(|m| m.away > 0).count();
            gone += 5 - p.crew.len();
            assert!(p.crew.iter().any(|m| m.name == "Dee Moss"), "never weak");
            for safe in ["Lulu Reyes", "Sal Kim", "Kiki Lyle"] {
                assert!(p.crew.iter().any(|m| m.name == safe && m.up()));
            }
        }
        assert!((60..=130).contains(&hurt), "{hurt}");
        assert!((50..=110).contains(&jail), "{jail}");
        assert!((12..=55).contains(&gone), "{gone}");
    }

    #[test]
    fn beds_and_cells_empty_out_and_bail_is_faster() {
        let mut w = kid();
        let p = &mut w.players[0];
        p.crew[0].hurt = true;
        p.crew[1].away = 2;
        p.crew_rests(168, &["Ox Pike".into()]);
        assert_eq!(p.crew[0].down(), Some(Down::Weak));
        assert_eq!(p.crew[1].down(), Some(Down::Jail(1)));
        assert!(!(p.team_for(Approach::Force, None).iter()).any(|m| m.name == "Ox Pike"));
        // Hurt in this week's fight: still in bed for the next one.
        p.crew[2].hurt = true;
        p.crew_rests(336, &[]);
        assert!(p.crew[2].hurt && p.crew[1].up());
        assert_eq!(p.crew[1].loyalty, 55);
        p.crew[3].away = 5;
        let cost = p.bail_cost().unwrap();
        w.spend(ID, crate::Spend::Bail, "").unwrap();
        let p = &w.players[0];
        assert_eq!((p.cash, p.crew[3].loyalty >= 70), (5_000 - cost, true));
        assert!(p.crew[3].up() && p.bail_cost().is_none());
    }

    #[test]
    fn an_old_crew_still_loads() {
        let old = r#"(name:"Tommy Vance",trait_:Muscle,loyalty:70,hurt:true)"#;
        let m: CrewMember = ron::from_str(old).unwrap();
        assert_eq!((m.level(), m.down()), (Level::Rookie, Some(Down::Hurt)));
    }
}
