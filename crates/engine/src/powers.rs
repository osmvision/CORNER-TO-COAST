//! Levels one to ten each bring a choice: one power of two, kept for the whole life. The picks
//! follow three themes (muscle, mouth, money), and what was picked most gives the player the name
//! the street uses. The words and the pairs are in data/powers.ron; what each power is worth is
//! here, and the places that use it ask `edge` or `has_power` by id.
//!
//! Also "only you": the choices of a card that belong to one kind of player, and why.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::calendar::TICKS_PER_WEEK;
use crate::identity::{Background, Temperament};
use crate::player::{Choice, Entry, GameError, Player, Tone, tx};
use crate::world::Text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Muscle,
    Mouth,
    Money,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Muscle, Theme::Mouth, Theme::Money];

    /// How a card's `requires` names it, as in `street:mouth`.
    pub fn id(self) -> &'static str {
        match self {
            Theme::Muscle => "muscle",
            Theme::Mouth => "mouth",
            Theme::Money => "money",
        }
    }

    pub fn name(self) -> Text {
        match self {
            Theme::Muscle => tx("Muscle", "Muscle"),
            Theme::Mouth => tx("Mouth", "Tchatche"),
            Theme::Money => tx("Money", "Argent"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct StreetPower {
    pub id: String,
    /// The level of data/titles.ron that offers it.
    pub level: usize,
    pub theme: Theme,
    pub name: Text,
    pub line: Text,
}

#[derive(Clone, Debug, Deserialize)]
struct Called {
    lead: Theme,
    /// The second theme, when it is strong enough to show.
    #[serde(default)]
    then: Option<Theme>,
    name: Text,
}

#[derive(Debug, Deserialize)]
struct Data {
    powers: Vec<StreetPower>,
    first: Vec<Called>,
    grown: Vec<Called>,
}

/// What the player picked, and what the street made of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Path {
    /// Power ids, in the order they were picked.
    pub picks: Vec<String>,
    /// No choice is offered before this tick, so an old save meets its own one at a time.
    pub next: u64,
    /// The street name, once there is one.
    pub called: Option<Text>,
    /// Which set of levels the reputation was earned on: 0 for a life from before `OLD_LADDER`
    /// was stretched. See `new_ladder`.
    pub ladder: u8,
}

/// The reputation each level asked for when all of them fitted in the first year.
const OLD_LADDER: [u32; 12] = [0, 40, 100, 190, 320, 520, 800, 1200, 1750, 2500, 3500, 5000];
pub(crate) const LADDER: u8 = 1;

/// Weeks between two choices when several are waiting.
const GAP_WEEKS: u64 = 4;
/// The street decides on a name at these picks, and leaves it alone in between.
const NAMING: [usize; 3] = [1, 4, 8];
/// From this many picks on, a mix of two themes has its own name.
const GROWN: usize = 4;

// What the powers are worth. The sentences of data/powers.ron say the same numbers (see the tests).
pub(crate) const ODDS: i64 = 8;
pub(crate) const COOL: i16 = 4;
pub(crate) const LOYALTY: i64 = 15;
pub(crate) const FEAR: i64 = 4;
pub(crate) const RENT: i64 = 5;
const HAGGLE: i64 = 15;
const BADGE: i64 = 25;
const FAVOURS: i64 = 15;
const POT: i64 = 20;
const BAGS: i64 = 20;
const DEEP: i64 = 20;
const TILL: i64 = 15;
const ROAD: i64 = 5;
const GUARD: i64 = 20;

fn data() -> &'static Data {
    static DATA: OnceLock<Data> = OnceLock::new();
    DATA.get_or_init(|| {
        ron::from_str(include_str!("../../../data/powers.ron")).expect("data/powers.ron is valid")
    })
}

pub fn street_powers() -> &'static [StreetPower] {
    &data().powers
}

pub fn street_power(id: &str) -> Option<&'static StreetPower> {
    street_powers().iter().find(|p| p.id == id)
}

/// The two powers a level offers; nothing at the bottom and at the very top.
pub fn powers_at(level: usize) -> Vec<&'static StreetPower> {
    (street_powers().iter())
        .filter(|p| p.level == level)
        .collect()
}

impl Player {
    pub fn has_power(&self, id: &str) -> bool {
        self.path.picks.iter().any(|p| p == id)
    }

    /// `n` for a player with this power, nothing for the others.
    pub(crate) fn edge(&self, id: &str, n: i64) -> i64 {
        if self.has_power(id) { n } else { 0 }
    }

    /// A number as this power changes it.
    pub(crate) fn sway(&self, id: &str, n: i64) -> i64 {
        let percent = match id {
            "haggle" => 100 - HAGGLE,
            "badge" => 100 - BADGE,
            "favours" => 100 - FAVOURS,
            "guard" => 100 - GUARD,
            "dice" => 100 + POT,
            "bags" => 100 + BAGS,
            "deep" => 100 + DEEP,
            "door" => 100 + TILL,
            "road" => 100 + ROAD,
            "walk" | "stash" | "quiet" => 50,
            "skin" | "hire" => 67,
            _ => 100,
        };
        if self.has_power(id) {
            n * percent / 100
        } else {
            n
        }
    }

    /// The choice waiting for the player: the lowest level reached without a pick, and its two
    /// powers. It waits as long as it takes; two never come at once.
    pub fn power_offer(&self, tick: u64) -> Option<(usize, Vec<&'static StreetPower>)> {
        if tick < self.path.next
            || self.in_first_night()
            || self.campaign_over()
            || self.life.regent.is_some()
        {
            return None;
        }
        (1..=self.level())
            .map(|l| (l, powers_at(l)))
            .find(|(_, two)| !two.is_empty() && !two.iter().any(|p| self.has_power(&p.id)))
    }

    /// The themes picked, the strongest first; of two as strong, the one picked first.
    fn themes(&self) -> Vec<(Theme, usize)> {
        let mut all: Vec<(Theme, usize)> = Vec::new();
        for p in self.path.picks.iter().filter_map(|id| street_power(id)) {
            match all.iter_mut().find(|(t, _)| *t == p.theme) {
                Some((_, n)) => *n += 1,
                None => all.push((p.theme, 1)),
            }
        }
        all.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        all
    }

    /// What the player is known for, once they have picked anything.
    pub fn known_for(&self) -> Option<Theme> {
        self.themes().first().map(|(t, _)| *t)
    }

    fn find_name(&self) -> Option<&'static Text> {
        let themes = self.themes();
        let (lead, n) = *themes.first()?;
        let grown = self.path.picks.len() >= GROWN;
        let then = (themes.get(1))
            .filter(|(_, m)| grown && m * 2 >= n)
            .map(|(t, _)| *t);
        let names = if grown { &data().grown } else { &data().first };
        (names.iter())
            .find(|c| c.lead == lead && c.then == then)
            .map(|c| &c.name)
    }

    pub(crate) fn pick_power(&mut self, tick: u64, id: &str) -> Result<Entry, GameError> {
        let (_, two) = self.power_offer(tick).ok_or(GameError::ChoiceClosed)?;
        let p = (two.into_iter().find(|p| p.id == id)).ok_or(GameError::ChoiceClosed)?;
        self.path.picks.push(p.id.clone());
        self.path.next = tick + GAP_WEEKS * TICKS_PER_WEEK;
        let mut text = tx(
            format!("{}. {}", p.name.en, p.line.en),
            format!("{}. {}", p.name.fr, p.line.fr),
        );
        if NAMING.contains(&self.path.picks.len())
            && let Some(name) = self.find_name()
            && self.path.called.as_ref() != Some(name)
        {
            text.en
                .push_str(&format!(" People have started calling you {}.", name.en));
            text.fr
                .push_str(&format!(" On commence à t'appeler {}.", name.fr));
            self.path.called = Some(name.clone());
        }
        self.note(tick, text, Tone::Good);
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    /// An heir gets the ground and the money, not the habits: they choose their own, in time.
    pub(crate) fn path_inherits(&mut self, tick: u64) {
        self.path = Path {
            next: tick + GAP_WEEKS * TICKS_PER_WEEK,
            ladder: self.path.ladder,
            ..Path::default()
        };
    }

    /// A life saved on the old levels keeps its level, and how far it was into it.
    pub(crate) fn new_ladder(&mut self) {
        if self.path.ladder == LADDER {
            return;
        }
        self.path.ladder = LADDER;
        let level = OLD_LADDER.iter().rposition(|r| self.rep >= *r).unwrap_or(0);
        let now = |l: usize| crate::progress::titles()[l].rep;
        let was = self.rep;
        self.rep = match OLD_LADDER.get(level + 1) {
            Some(top) => {
                let (done, all) = (was - OLD_LADDER[level], top - OLD_LADDER[level]);
                now(level) + (now(level + 1) - now(level)) * done / all
            }
            None => now(level) + was - OLD_LADDER[level],
        };
        // The next recap must not count this as reputation won.
        if let Some(s) = &mut self.seen {
            s.rep = (s.rep + self.rep).saturating_sub(was);
        }
    }

    /// Fills `{street}` with the player's street name, or their first name before they have one.
    pub(crate) fn name_street_in(&self, text: Text) -> Text {
        if !text.en.contains("{street}") && !text.fr.contains("{street}") {
            return text;
        }
        let first = self.name.split_whitespace().next().unwrap_or(&self.name);
        let (en, fr) = (self.path.called.as_ref()).map_or((first, first), |n| (&*n.en, &*n.fr));
        tx(put_name(&text.en, en), put_name(&text.fr, fr))
    }

    /// Facts about who the player is, as flags: `temper:cool`, `from:juvie`, `street:mouth`,
    /// `power:dice`. A background is one person's own: an heir has none of these.
    pub(crate) fn is_known_as(&self, kind: &str, what: &str) -> bool {
        match kind {
            "temper" => what == temper_id(self.identity.temperament),
            "from" => self.life.generation == 1 && what == from_id(self.identity.background),
            "street" => self.known_for().is_some_and(|t| t.id() == what),
            "power" => self.has_power(what),
            _ => false,
        }
    }

    /// Why a choice is there for this player and not for others: "you're a hothead". `None` for a
    /// choice anybody could get.
    pub fn only_you(&self, c: &Choice) -> Option<Text> {
        let asked = c.needs_trait.iter().map(|t| format!("trait:{t}"));
        let why =
            asked
                .chain(c.requires.iter().cloned())
                .find_map(|f| match f.split_once(':')? {
                    ("trait", t) => trait_why(t),
                    ("temper", "hothead") => trait_why("Hothead"),
                    ("temper", "smooth") => trait_why("Charmer"),
                    ("temper", "careful") => trait_why("Careful"),
                    ("temper", _) => Some(tx("you keep a cool head", "tu gardes la tête froide")),
                    ("from", "juvie") => Some(tx(
                        "you did two years in juvie",
                        "tu as fait deux ans en centre fermé",
                    )),
                    ("from", "greyhound") => {
                        Some(tx("you came in on the bus", "tu es arrivé[|e] par le car"))
                    }
                    ("from", _) => Some(tx(
                        "you were born on this street",
                        "tu es né[|e] dans cette rue",
                    )),
                    ("street" | "power", _) => {
                        Some(tx("they call you {street}", "on t'appelle {street}"))
                    }
                    _ => None,
                })?;
        Some(self.says(&self.name_street_in(why)))
    }
}

/// Puts a name in the text, with a capital where a sentence or a quote begins.
fn put_name(text: &str, name: &str) -> String {
    let mut out = String::new();
    let mut parts = text.split("{street}");
    out.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let before = out.trim_end_matches([' ', '\u{a0}']).chars().last();
        if before.is_none_or(|c| ".!?\"«“".contains(c)) {
            let mut c = name.chars();
            out.extend(c.next().into_iter().flat_map(char::to_uppercase));
            out.push_str(c.as_str());
        } else {
            out.push_str(name);
        }
        out.push_str(part);
    }
    out
}

fn temper_id(t: Temperament) -> &'static str {
    match t {
        Temperament::Cool => "cool",
        Temperament::Hothead => "hothead",
        Temperament::Smooth => "smooth",
        Temperament::Careful => "careful",
    }
}

fn from_id(b: Background) -> &'static str {
    match b {
        Background::Block => "block",
        Background::Juvie => "juvie",
        Background::Greyhound => "greyhound",
    }
}

fn trait_why(name: &str) -> Option<Text> {
    let (en, fr) = match name {
        "Hothead" => ("you're a hothead", "tu démarres au quart de tour"),
        "Careful" => ("you're careful", "tu es prudent[|e]"),
        "Charmer" => ("you're a smooth talker", "tu sais parler aux gens"),
        "Bookish" => ("you know the books", "tu sais lire les comptes"),
        "Loyal" => ("you're loyal", "tu es loyal[|e]"),
        "Greedy" => ("you love money", "tu aimes l'argent"),
        "Pious" => ("you still pray", "tu pries encore"),
        "Cold" => ("you're cold", "tu es froid[|e]"),
        _ => return None,
    };
    Some(tx(en, fr))
}

impl crate::World {
    /// The player's pick for the level that waits.
    pub fn pick_power(&mut self, id: &str, power: &str) -> Result<Entry, GameError> {
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let entry = p.pick_power(tick, power)?;
        p.mark_seen(tick);
        Ok(entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hood::Approach;
    use crate::player::{Act, PEffect, situations};
    use crate::progress::{street_player, titles};
    use crate::{Difficulty, World, life_events};

    const ID: &str = "path-test-0001";

    fn with(ids: &[&str]) -> Player {
        let mut p = street_player();
        p.ensure_hood();
        p.path.picks = ids.iter().map(|s| s.to_string()).collect();
        p
    }

    #[test]
    fn ten_levels_offer_two_powers_of_two_themes() {
        for level in 0..=titles().len() {
            let two = powers_at(level);
            if !(1..=10).contains(&level) {
                assert!(two.is_empty(), "level {level}");
                continue;
            }
            assert_eq!(two.len(), 2, "level {level}");
            assert_ne!(two[0].theme, two[1].theme, "level {level}");
        }
        for t in Theme::ALL {
            let n = street_powers().iter().filter(|p| p.theme == t).count();
            assert!(n >= 6, "{t:?}: {n}");
        }
        for p in street_powers() {
            for x in [&p.line.en, &p.line.fr] {
                assert!(x.split_whitespace().count() <= 14, "{}: {x}", p.id);
                assert!(x.ends_with('.') && !x.contains('*'), "{}: {x}", p.id);
            }
        }
        for (names, n) in [(&data().first, 3), (&data().grown, 9)] {
            assert_eq!(names.len(), n);
            assert!(
                (names.iter()).all(|c| !c.name.fr.contains('[') && c.then != Some(c.lead)),
                "a street name fits anybody"
            );
        }
    }

    #[test]
    fn the_sentences_say_the_numbers_the_engine_uses() {
        for (id, n) in [
            ("stare", ODDS),
            ("tongue", ODDS),
            ("haggle", HAGGLE),
            ("dice", POT),
            ("bags", BAGS),
            ("guard", GUARD),
            ("welcome", LOYALTY),
            ("badge", BADGE),
            ("rent", RENT),
            ("deep", DEEP),
            ("door", TILL),
            ("ghost", COOL.into()),
            ("road", ROAD),
            ("fear", FEAR),
            ("favours", FAVOURS),
        ] {
            let line = &street_power(id).expect(id).line;
            for x in [&line.en, &line.fr] {
                let said = x
                    .split(|c: char| !c.is_ascii_digit())
                    .any(|w| w == n.to_string());
                assert!(said, "{id} is worth {n}: {x}");
            }
        }
    }

    #[test]
    fn every_power_changes_something_the_player_sees() {
        let bare = |p: &mut Player| {
            (p.cash, p.respect, p.heat) = (1_000, 40, 50);
            p.corners = 3;
            p.crew = (0..6)
                .map(|i| crate::CrewMember::new(format!("N{i}"), crate::Trait::Loyal, 50))
                .collect();
            p.crew[0].away = 3;
        };
        let read = |p: &Player| {
            let odds = |a| p.odds("overpass", a);
            [
                i64::from(odds(Approach::Force).chance),
                i64::from(odds(Approach::Talk).chance),
                -odds(Approach::Pay).cash,
                p.dice_pays()[3],
                p.round_take(),
                p.bail_cost().map_or(0, |c| -c),
                p.take_bonus(),
                p.stash_limit(),
                -p.recruit_cost(),
                -p.spend_cost(crate::Spend::Scout, "overpass").unwrap_or(0),
                -i64::from(p.respect_needed()),
            ]
        };
        let mut plain = with(&[]);
        bare(&mut plain);
        for (id, i) in [
            ("stare", 0),
            ("tongue", 1),
            ("haggle", 2),
            ("dice", 3),
            ("bags", 4),
            ("badge", 5),
            ("rent", 6),
            ("deep", 7),
            ("hire", 8),
            ("guard", 10),
        ] {
            let mut p = with(&[id]);
            bare(&mut p);
            let (now, was) = (read(&p), read(&plain));
            for k in 0..now.len() {
                match k == i {
                    true => assert!(now[k] > was[k], "{id} does nothing: {now:?} {was:?}"),
                    false => assert_eq!(now[k], was[k], "{id} moves number {k} too"),
                }
            }
        }
        // The rest only shows when something happens.
        let hurt = |ids: &[&str]| {
            let mut p = with(ids);
            p.apply(9_000, &[PEffect::Health(-30)]);
            p.life.health
        };
        assert!(hurt(&["skin"]) > hurt(&[]));
        let hidden = |ids: &[&str]| {
            let mut p = with(ids);
            (p.heat, p.hustle) = (60, 6);
            p.act(1, &mut crate::rng::Rng::for_tick(1, 1), Act::LayLow)
                .unwrap();
            p.heat
        };
        assert_eq!(hidden(&["ghost"]) + COOL as u8, hidden(&[]));
        let hired = |ids: &[&str]| {
            let mut p = with(ids);
            (p.cash, p.hustle) = (500, 6);
            p.act(1, &mut crate::rng::Rng::for_tick(1, 1), Act::Recruit)
                .unwrap();
            i64::from(p.crew.last().expect("hired").loyalty)
        };
        assert_eq!(hired(&["welcome"]), hired(&[]) + LOYALTY);
        let raided = |ids: &[&str]| {
            let mut p = with(ids);
            (p.cash, p.heat) = (1_000, 95);
            p.law.fill(4);
            p.apply(1, &[PEffect::Raid]);
            p.cash
        };
        assert_eq!(1_000 - raided(&["stash"]), (1_000 - raided(&[])) / 2);
    }

    #[test]
    fn a_level_waits_for_its_pick_and_two_never_come_at_once() {
        let mut p = street_player();
        assert_eq!(p.power_offer(0), None, "nothing at the bottom");
        p.gain_rep(0, titles()[4].rep);
        let (level, two) = p.power_offer(0).expect("four levels, the first one first");
        assert_eq!(level, 1);
        assert_eq!(p.pick_power(0, "dice"), Err(GameError::ChoiceClosed));
        let line = p.pick_power(0, &two[0].id).unwrap();
        assert!(line.text.en.contains("calling you the Fist"));
        assert_eq!(p.pick_power(0, &two[1].id), Err(GameError::ChoiceClosed));
        assert_eq!(
            p.power_offer(0),
            None,
            "the next one lets the player breathe"
        );
        let later = GAP_WEEKS * TICKS_PER_WEEK;
        assert_eq!(p.power_offer(later).map(|o| o.0), Some(2));
        assert_eq!(p.power_offer(later * 50).map(|o| o.0), Some(2), "it waits");
        for (i, id) in ["haggle", "bags", "welcome"].iter().enumerate() {
            p.pick_power(later * (i as u64 + 1), id).unwrap();
        }
        assert_eq!(p.power_offer(later * 90), None, "nothing left to pick");
        p.path_inherits(500);
        assert_eq!((p.path.picks.len(), &p.path.called), (0, &None));
        assert_eq!(p.power_offer(500), None);
        assert!(p.power_offer(500 + later).is_some(), "an heir chooses too");
    }

    #[test]
    fn the_name_follows_the_mix() {
        for (ids, name) in [
            (vec!["stare"], "the Fist"),
            (vec!["tongue"], "the Mouth"),
            (vec!["stare", "skin", "guard", "walk"], "the Hammer"),
            (vec!["stare", "haggle", "skin", "badge"], "the Sheriff"),
            (vec!["tongue", "haggle", "skin", "guard"], "the Judge"),
            (vec!["tongue", "dice", "bags", "rent"], "the Bank"),
        ] {
            assert_eq!(with(&ids).find_name().unwrap().en, name, "{ids:?}");
        }
        // Whatever the picks, there is a name.
        for mask in 0u32..1 << 10 {
            let ids: Vec<&str> = (1..=10)
                .map(|l| powers_at(l)[(mask >> (l - 1) & 1) as usize].id.as_str())
                .collect();
            for n in 1..=10 {
                assert!(with(&ids[..n]).find_name().is_some(), "{:?}", &ids[..n]);
            }
        }
    }

    #[test]
    fn people_use_the_name_and_start_a_sentence_with_a_capital() {
        let mut p = with(&["stare"]);
        p.name = "Rosa Vance".into();
        let say = |p: &Player| {
            p.name_corner(tx(
                "\"{street}, sit.\" So {street} sat.",
                "« {street}, assis. » Et {street} s'assoit.",
            ))
        };
        assert_eq!(say(&p).en, "\"Rosa, sit.\" So Rosa sat.");
        p.path.called = p.find_name().cloned();
        assert_eq!(say(&p).en, "\"The Fist, sit.\" So the Fist sat.");
        assert_eq!(say(&p).fr, "« Le Poing, assis. » Et le Poing s'assoit.");
    }

    /// The choices only one kind of player gets.
    fn only() -> Vec<(&'static str, &'static Choice)> {
        let own = |c: &Choice| {
            c.needs_trait.is_some()
                || (c.requires.iter()).any(|f| {
                    ["temper:", "from:", "street:", "power:"]
                        .iter()
                        .any(|k| f.starts_with(k))
                })
        };
        (situations().iter().chain(life_events()))
            .flat_map(|s| s.choices.iter().map(|c| (s.id.as_str(), c)))
            .filter(|(_, c)| own(c))
            .collect()
    }

    #[test]
    fn only_you_choices_say_why_and_ask_for_somebody_who_exists() {
        let all = only();
        assert!((23..=32).contains(&all.len()), "{}", all.len());
        let people = |k: &str, w: &str| match k {
            "temper" => ["cool", "hothead", "smooth", "careful"].contains(&w),
            "from" => ["block", "juvie", "greyhound"].contains(&w),
            "street" => Theme::ALL.iter().any(|t| t.id() == w),
            "power" => street_power(w).is_some(),
            _ => true,
        };
        let p = with(&["stare"]);
        for (card, c) in all {
            let why = p.only_you(c).unwrap_or_else(|| panic!("{card}: no reason"));
            assert!(!why.fr.contains(['[', '{']) && !why.en.is_empty());
            for f in &c.requires {
                if let Some((k, w)) = f.split_once(':') {
                    assert!(people(k, w), "{card}: nobody is {f}");
                }
            }
        }
        // Each kind of player reads their own reason.
        let mut reasons: Vec<String> = [
            "temper:cool",
            "temper:hothead",
            "temper:smooth",
            "temper:careful",
            "from:block",
            "from:juvie",
            "from:greyhound",
            "street:muscle",
        ]
        .iter()
        .map(|f| {
            let mut c = situations()[0].choices[0].clone();
            c.requires = vec![f.to_string()];
            p.only_you(&c).expect(f).en
        })
        .collect();
        assert_eq!(reasons[0], "you keep a cool head");
        assert_eq!(reasons[1], "you're a hothead");
        reasons.sort();
        reasons.dedup();
        assert_eq!(reasons.len(), 8, "{reasons:?}");
        let plain = &situations()[0].choices[0];
        assert_eq!(p.only_you(plain), None);
    }

    #[test]
    fn whoever_they_are_the_opening_has_something_only_for_them() {
        for background in ["block", "juvie", "greyhound"] {
            for temper in ["cool", "hothead", "smooth", "careful"] {
                let who = crate::Identity::parse("woman", "you", background, temper).unwrap();
                let mut w: World = crate::starting_world(3).unwrap();
                let city = w.cities[0].id.clone();
                w.join_as(ID, "Rosa", "", &city, who, Difficulty::Medium)
                    .unwrap();
                let p = &w.players[0];
                let n = (crate::FIRST_NIGHT.iter())
                    .filter_map(|id| crate::situation(id))
                    .flat_map(|s| &s.choices)
                    .filter(|c| p.choice_open(c) && p.only_you(c).is_some())
                    .count();
                assert_eq!(n, 2, "{background}, {temper}");
            }
        }
    }

    #[test]
    fn a_life_from_before_the_powers_gets_them_one_at_a_time() {
        let mut p = street_player();
        p.rep = titles()[9].rep;
        let old = ron::to_string(&p).unwrap();
        let cut = old.find(",path:").expect("saved");
        let last = "ladder:0)";
        let end = cut + old[cut..].find(last).expect("saved") + last.len();
        let p: Player = ron::from_str(&format!("{}{}", &old[..cut], &old[end..])).unwrap();
        assert_eq!(p.path, Path::default());
        assert_eq!(p.power_offer(10_000).map(|o| o.0), Some(1));
    }

    #[test]
    fn a_life_from_before_the_long_ladder_keeps_its_level() {
        let old_level = |rep| OLD_LADDER.iter().rposition(|r| rep >= *r).unwrap();
        let mut last = 0;
        for rep in 0..6_000 {
            let mut p = street_player();
            p.rep = rep;
            p.mark_seen(1);
            p.new_ladder();
            assert_eq!(p.level(), old_level(rep), "{rep}");
            assert!(p.rep >= last && p.events.is_empty(), "{rep}");
            assert_eq!(p.recap(2).rep, 0, "{rep}");
            last = p.rep;
            p.new_ladder();
            assert_eq!(p.rep, last, "only once");
        }
        let mut w: World = crate::starting_world(3).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Rosa", "", &city).unwrap();
        w.players[0].rep = titles()[2].rep;
        w.upgrade();
        assert_eq!(
            w.players[0].rep,
            titles()[2].rep,
            "a new life is left alone"
        );
    }

    /// Plays the opening for everybody, taking the first, second or last open choice each time.
    #[test]
    fn no_level_and_no_power_before_the_opening_is_over() {
        for background in ["block", "juvie", "greyhound"] {
            for temper in ["cool", "hothead", "smooth", "careful"] {
                for take in [0, 1, 9] {
                    let who = crate::Identity::parse("man", "you", background, temper).unwrap();
                    let mut w: World = crate::starting_world(3).unwrap();
                    let city = w.cities[0].id.clone();
                    w.join_as(ID, "Rosa", "", &city, who, Difficulty::Easy)
                        .unwrap();
                    while w.players[0].in_first_night() {
                        let p = &w.players[0];
                        assert_eq!(p.power_offer(w.tick), None);
                        let id = p.situation.clone().unwrap();
                        let open: Vec<usize> = (crate::situation(&id).unwrap().choices.iter())
                            .enumerate()
                            .filter(|(_, c)| p.choice_open(c))
                            .map(|(i, _)| i)
                            .collect();
                        let i = open[take.min(open.len() - 1)];
                        w.choose(ID, &id, i).unwrap();
                    }
                    let p = &w.players[0];
                    assert_eq!(p.level(), 0, "{background}, {temper}, {take}: {}", p.rep);
                    assert_eq!(p.power_offer(w.tick), None);
                    let near = titles()[1].rep - p.rep;
                    assert!(near <= 60, "the first level is a week or two away: {near}");
                }
            }
        }
    }
}
