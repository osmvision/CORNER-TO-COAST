//! The life campaign's rules: age, stage, the body, prison, heirs, endings and the skip.
//!
//! See docs/life-campaign.md. The storylet and ending types live in player.rs and life.rs; this
//! module gives them their meaning. A life runs in weekly turns from 1980 to the end of 2004.
//! From 2005 the character is old (`Stage::LastChapter`) and each turn is a whole year, until
//! they die or retire and the story's ending is chosen.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::calendar::{TICKS_PER_WEEK, date_at};
use crate::echo::Owed;
use crate::hood::{Holder, corners, districts};
use crate::identity::Temperament;
use crate::life::{Ending, endings, life_events};
use crate::player::{
    CARRY_MAX, Choice, CrewMember, Entry, GameError, PEffect, Player, Situation, Stage, Stat, Tone,
    situation, situations, tx,
};
use crate::rng::{Rng, fnv};
use crate::world::{Text, World};

/// Every life starts on New Year's Day of this year.
pub const START_YEAR: i32 = 1980;
pub const START_AGE: u8 = 16;
/// From this year on the character is old: the last chapter, one year per turn.
pub const OLD_AGE_YEAR: i32 = 2005;
/// A sentence this long (ten years) ends the life: the heir takes over.
pub const LIFE_SENTENCE_WEEKS: u16 = 520;
/// Below this Health only resting (Lay low) is possible.
pub const HURT_HEALTH: u8 = 25;
/// Below this Nerve, panic choices (those that cost Nerve) are locked.
pub const PANIC_NERVE: u8 = 20;
/// The youngest child who can take over without a regent.
pub const HEIR_MIN_AGE: u8 = 14;
/// A regent runs things until a young heir reaches this age.
pub const COMING_OF_AGE: u8 = 16;
/// Childhood is over after this many weeks.
pub const CHILDHOOD_WEEKS: u64 = 10;
/// Natural death can come from this age, and always comes at `OLDEST`.
pub const OLD_AGE_DEATH: u8 = 60;
pub const OLDEST: u8 = 90;
/// Used when no full ending in data/endings.ron fits.
pub const FALLBACK_ENDING: &str = "end_of_the_line";
/// Used when no early ending in data/endings.ron fits.
pub const FALLBACK_EARLY_ENDING: &str = "cut_short";
/// A repeatable card stays out of the draw this many weeks after it was answered.
pub const COOLDOWN_WEEKS: u64 = 40;
/// The longest the life story ever makes the player wait for its next card.
const STORY_GAP_MOST: u64 = 40;
/// After this long without any card, the small ones of `data/life_quiet.ron` may come up.
const QUIET_WEEKS: u64 = 26;
/// Robin is 12 in 1980.
const ROBIN_BORN: i32 = 1968;
/// Family keeps its Bond across a succession.
const FAMILY: [&str; 2] = ["mom", "robin"];
/// Flags about one person's own heart and body: an heir does not inherit them.
const PERSONAL: [&str; 14] = [
    "alone_by_choice",
    "close_call",
    "did_ninety",
    "died",
    "died_young",
    "engaged",
    "forebear_inside",
    "inside",
    "inside_for_life",
    "love_grace",
    "love_left",
    "love_sol",
    "love_waits",
    "together",
];
const CHILD_NAMES: [&str; 12] = [
    "Jordan", "Alex", "Sam", "Casey", "Jamie", "Morgan", "Taylor", "Riley", "Avery", "Quinn",
    "Reese", "Devon",
];

/// Everything the life campaign adds to a player. Every field has a default, so saves from
/// before the life campaign load as a 16-year-old in good health.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Life {
    pub age: u8,
    /// The calendar year the life has reached; 0 in saves from before the life campaign.
    pub year: i32,
    pub stage: Stage,
    /// 0 to 100. At 0 the character dies; below 25 they can only rest.
    pub health: u8,
    /// 0 to 100. Below 20, panic choices are locked.
    pub nerve: u8,
    /// 0 to 100: how the neighbourhood sees you.
    pub heart: u8,
    /// Hothead, Careful, Charmer, Bookish, Loyal, Greedy, Pious, Cold.
    pub traits: Vec<String>,
    /// One counter per multi-year arc.
    pub arcs: BTreeMap<String, u8>,
    /// Cast id to Bond, -100 to 100.
    pub bonds: BTreeMap<String, i16>,
    /// The tick a prison sentence ends; `Some` while inside.
    pub prison_until: Option<u64>,
    pub children: Vec<Child>,
    /// 1 for the first life, +1 with each heir.
    pub generation: u32,
    /// The people who held the name before, oldest first.
    pub lineage: Vec<Forebear>,
    /// The bloodline's reputation, -3 to 3.
    pub family_name: i8,
    /// The year the current character took over.
    pub took_over: i32,
    /// The ending id once the campaign is over (see `ending`).
    pub ending: Option<String>,
    /// The tick the campaign ended.
    pub ended: Option<u64>,
    /// The next stage, offered on a card: accept or decline it.
    pub promotion: Option<Stage>,
    /// The year an offer was turned down: it comes back the next year.
    pub declined: Option<i32>,
    /// The life just ended this way; settled at the end of the move.
    pub fallen: Option<Fall>,
    /// Someone running things until a young heir comes of age.
    pub regent: Option<Regent>,
    /// The Year in the Ledger, one per year lived, oldest first.
    pub years: Vec<YearReport>,
    pub year_mark: Option<YearMark>,
    /// This year's biggest moments so far.
    pub headlines: Vec<Headline>,
    /// The last handover, for the succession screen. Clear it with `World::clear_succession`.
    pub succession: Option<Succession>,
    /// What the last fast-forward skipped.
    pub skip: Option<Skip>,
    /// When each repeatable card was last answered, for its cooldown.
    pub answered: BTreeMap<String, u64>,
    /// The life story's next card waits until this tick.
    pub story_next: u64,
    /// When the player last met somebody new.
    pub last_stranger: u64,
    /// Choices that have yet to come back, and the ones that did (see `echo`).
    pub echoes: Vec<Owed>,
    pub echoed: Vec<String>,
    /// The tick the last one came back.
    pub echo_at: u64,
    /// What was still owed when the life ended: the last page's closing lines.
    pub afterword: Vec<Text>,
}

impl Default for Life {
    fn default() -> Self {
        Life {
            age: START_AGE,
            year: 0,
            stage: Stage::Childhood,
            health: 80,
            nerve: 60,
            heart: 50,
            traits: Vec::new(),
            arcs: BTreeMap::new(),
            bonds: BTreeMap::new(),
            prison_until: None,
            children: Vec::new(),
            generation: 1,
            lineage: Vec::new(),
            family_name: 0,
            took_over: START_YEAR,
            ending: None,
            ended: None,
            promotion: None,
            declined: None,
            fallen: None,
            regent: None,
            years: Vec::new(),
            year_mark: None,
            headlines: Vec::new(),
            succession: None,
            skip: None,
            answered: BTreeMap::new(),
            story_next: 0,
            last_stranger: 0,
            echoes: Vec::new(),
            echoed: Vec::new(),
            echo_at: 0,
            afterword: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Child {
    pub name: String,
    /// The tick they were born.
    pub born: u64,
}

impl Child {
    pub fn age(&self, now: u64) -> u8 {
        years_between(self.born, now)
    }
}

/// Whole years between two ticks (a tick is 7 hours).
fn years_between(from: u64, to: u64) -> u8 {
    let days = to.saturating_sub(from) * 7 / 24;
    (days * 100 / 36_525).min(255) as u8
}

/// How a life ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Fall {
    /// The text id names the cause ("health", "old_age", or a storylet's own).
    Death(String),
    /// Ten years or more.
    Sentence(u16),
    /// Stepped away in old age.
    Retired,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Forebear {
    pub name: String,
    pub nickname: String,
    pub born: i32,
    /// The year they took over and the year their life ended.
    pub from: i32,
    pub to: i32,
    pub end: Fall,
    pub summary: Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeirKind {
    /// A child aged 14 or over.
    Child,
    Robin,
    /// A loyal crew member.
    Protege,
    /// A child under 14: a regent ran things until they turned 16.
    YoungChild,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Regent {
    pub name: String,
    pub loyalty: u8,
}

/// What the succession screen shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Succession {
    pub tick: u64,
    pub forebear: Forebear,
    pub heir: String,
    pub kind: HeirKind,
    /// The heir's age when they took over (16 after a regency).
    pub age: u8,
    pub regent: Option<String>,
    /// Weeks the regent ran things.
    pub regency_weeks: u32,
    /// Cash before the handover and what the heir got.
    pub cash_before: i64,
    pub cash: i64,
    pub respect: i32,
    /// The three strongest enemies, carried over at half intensity.
    pub enemies: Vec<(String, i16)>,
    pub corners_kept: u32,
    pub corners_lost: u32,
    /// The old boss is alive, in prison.
    pub inside: bool,
    /// False when the old character died in the last chapter: the heir is named for the
    /// epilogue, and the campaign ends instead of going on.
    pub took_over: bool,
}

/// The Year in the Ledger: the special edition at each year's end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct YearReport {
    pub year: i32,
    /// The tick it was printed, so the app can tell a fresh one from one already read.
    pub tick: u64,
    /// The character's age at the end of the year.
    pub age: u8,
    /// Up to three, biggest first.
    pub headlines: Vec<Text>,
    pub cash: i64,
    pub respect: i64,
    pub corners: i64,
    pub joined: Vec<String>,
    pub lost: Vec<String>,
    /// Next year's goal.
    pub goal: Text,
}

/// How things stood when the year began.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YearMark {
    pub year: i32,
    pub cash: i64,
    pub respect: i32,
    pub corners: u32,
    pub crew: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Headline {
    pub score: u8,
    pub text: Text,
}

/// What a fast-forward passed over: what it brought, and what it cost.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Skip {
    /// Turns skipped: weeks, or years in the last chapter.
    pub turns: u32,
    pub cash: i64,
    pub heat: i64,
    pub respect: i64,
    #[serde(default)]
    pub health: i64,
    /// Out of town, not in a cell or in old age: the deal of `AWAY_TAKE` and the rest applied.
    #[serde(default)]
    pub gone: bool,
    /// What nobody collected meanwhile.
    #[serde(default)]
    pub lost: i64,
    /// The running total, turn by turn.
    #[serde(default)]
    pub weeks: Vec<WeekAway>,
}

/// Where things stood after one of the turns skipped, against the day it all began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeekAway {
    pub cash: i64,
    pub heat: i64,
}

/// Out of town for a week: see `World::fast_forward`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Gone {
    /// What nobody was there to collect.
    lost: i64,
    /// Somebody already came by for nothing this week.
    told: bool,
}

/// Each week out of town: heat and respect lost, health back, and the percent of the take that
/// still comes in with nobody watching the till.
pub const AWAY_COOL: u8 = 12;
pub const AWAY_HEAL: u8 = 4;
pub const AWAY_RESPECT: i32 = 1;
pub const AWAY_TAKE: i64 = 60;
/// The longest trip in one go, and the longest stretch of a sentence, in weeks.
const TRIP_MOST: u32 = 8;
const CELL_MOST: u32 = 26;
/// Cards from this weight up will not wait for the player to come home.
const SMALL_CARD: u32 = 12;

/// An ending by id: from data/endings.ron, or one of the two built-in fallbacks.
pub fn ending(id: &str) -> Option<&'static Ending> {
    endings()
        .iter()
        .chain(fallback_endings())
        .find(|e| e.id == id)
}

fn fallback_endings() -> &'static [Ending] {
    static FALLBACK: std::sync::OnceLock<Vec<Ending>> = std::sync::OnceLock::new();
    FALLBACK.get_or_init(|| {
        let plain = |id: &str, early: bool, title: Text, body: Text| Ending {
            id: id.into(),
            title,
            body,
            epilogue: Vec::new(),
            early,
            priority: i32::MIN,
            requires: Vec::new(),
            lacks: Vec::new(),
            stages: Vec::new(),
            at_least: Vec::new(),
            at_most: Vec::new(),
        };
        vec![
            plain(
                FALLBACK_ENDING,
                false,
                tx("The End of the Line", "Le bout de la ligne"),
                tx(
                    "The paper runs one last story about the name. The block goes on without it.",
                    "Le journal publie un dernier article sur le nom. Le quartier continue sans lui.",
                ),
            ),
            plain(
                FALLBACK_EARLY_ENDING,
                true,
                tx("Cut Short", "Fauché trop tôt"),
                tx(
                    "Nobody was left to carry the name. A candle on the stoop for a week, then rain.",
                    "Personne n'était là pour porter le nom. Une bougie sur le perron une semaine, puis la pluie.",
                ),
            ),
        ]
    })
}

/// The stages are the chapters of the story. What the street calls the player is their level
/// (data/titles.ron), so no chapter is named after a rank.
pub fn stage_name(stage: Stage) -> Text {
    match stage {
        Stage::Childhood => tx("Chapter 1: Sixteen", "Chapitre 1 : Seize ans"),
        Stage::CornerKid => tx("Chapter 2: Your Street", "Chapitre 2 : Ta rue"),
        Stage::Crew => tx("Chapter 3: The Crew", "Chapitre 3 : L'équipe"),
        Stage::Boss => tx("Chapter 4: The City", "Chapitre 4 : La ville"),
        Stage::Kingpin => tx(
            "Chapter 5: Coast to Coast",
            "Chapitre 5 : D'un océan à l'autre",
        ),
        Stage::LastChapter => tx(
            "Chapter 6: What They'll Say",
            "Chapitre 6 : Ce qu'on dira de toi",
        ),
    }
}

/// What a chapter is about and what ends it, in a line (docs/life-campaign.md §7).
pub fn stage_goal(stage: Stage) -> Text {
    match stage {
        Stage::Childhood => tx(
            "Keep a roof over your family and learn the street. It ends after ten weeks.",
            "Garde un toit à ta famille et apprends la rue. Il se termine après dix semaines.",
        ),
        Stage::CornerKid => tx(
            "Make Laundry Row yours. It ends when you are 18, with three corners and 40 respect.",
            "Fais de la rue des Laveries ta rue. Il se termine à tes 18 ans, avec trois coins et 40 de respect.",
        ),
        Stage::Crew => tx(
            "Grow past your own street. It ends when you hold two districts, with 60 respect.",
            "Sors de ta rue et vois plus grand. Il se termine quand tu tiens deux quartiers, avec 60 de respect.",
        ),
        Stage::Boss => tx(
            "One gang runs this city. It ends the day you take it from them.",
            "Un seul gang tient cette ville. Il se termine le jour où tu la lui prends.",
        ),
        Stage::Kingpin => tx(
            "City after city, decide what the country becomes. It ends in 2005, when you are old.",
            "Ville après ville, décide de ce que devient le pays. Il se termine en 2005, quand la vieillesse arrive.",
        ),
        Stage::LastChapter => tx(
            "Decide what they will say about you, and who carries the name. It ends with you.",
            "Décide de ce qu'on dira de toi, et de qui portera le nom. Il se termine avec toi.",
        ),
    }
}

fn next_stage(stage: Stage) -> Option<Stage> {
    match stage {
        Stage::Childhood => Some(Stage::CornerKid),
        Stage::CornerKid => Some(Stage::Crew),
        Stage::Crew => Some(Stage::Boss),
        Stage::Boss => Some(Stage::Kingpin),
        Stage::Kingpin | Stage::LastChapter => None,
    }
}

fn trait_fr(name: &str) -> &str {
    match name.to_ascii_lowercase().as_str() {
        "hothead" => "Tête brûlée",
        "careful" => "Prudent[|e]",
        "charmer" => "[Charmeur|Charmeuse]",
        "bookish" => "Intello",
        "loyal" => "Loyal[|e]",
        "greedy" => "Avide",
        "pious" => "[Pieux|Pieuse]",
        "cold" => "Froid[|e]",
        _ => name,
    }
}

/// The trait a starting temperament gives, if it maps onto one.
pub(crate) fn temperament_trait(t: Temperament) -> Option<&'static str> {
    match t {
        Temperament::Hothead => Some("Hothead"),
        Temperament::Careful => Some("Careful"),
        Temperament::Smooth => Some("Charmer"),
        Temperament::Cool => None,
    }
}

fn clamp_stat(v: u8, n: i16) -> u8 {
    (v as i16 + n).clamp(0, 100) as u8
}

fn toward(v: u8, target: u8, step: u8) -> u8 {
    if v < target {
        (v + step).min(target)
    } else {
        v.saturating_sub(step).max(target)
    }
}

/// A cast id for a crew member: "Lulu Reyes" is "lulu".
fn cast_id(name: &str) -> String {
    name.split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Who would take over, and how.
struct Plan {
    kind: HeirKind,
    name: String,
    age: u8,
    regent: Option<Regent>,
}

impl Player {
    // ── Reading the life ──

    pub fn stat(&self, s: Stat) -> i64 {
        match s {
            Stat::Cash => self.cash,
            Stat::Respect => self.respect as i64,
            Stat::Heat => self.heat as i64,
            Stat::Health => self.life.health as i64,
            Stat::Nerve => self.life.nerve as i64,
            Stat::Heart => self.life.heart as i64,
        }
    }

    pub fn has_trait(&self, name: &str) -> bool {
        self.life
            .traits
            .iter()
            .any(|t| t.eq_ignore_ascii_case(name))
    }

    pub fn arc(&self, id: &str) -> u8 {
        self.life.arcs.get(id).copied().unwrap_or(0)
    }

    pub fn bond(&self, id: &str) -> i16 {
        self.life.bonds.get(id).copied().unwrap_or(0)
    }

    pub fn in_prison(&self) -> bool {
        self.life.prison_until.is_some()
    }

    pub fn campaign_over(&self) -> bool {
        self.life.ending.is_some()
    }

    /// Robin's age in a given year.
    pub fn robin_age(&self, year: i32) -> u8 {
        (year - ROBIN_BORN).clamp(0, 255) as u8
    }

    /// Districts where the player holds most of the corners.
    pub fn districts_held(&self) -> usize {
        districts()
            .iter()
            .filter(|d| {
                let all: Vec<_> = corners().iter().filter(|c| c.district == d.id).collect();
                let mine = all
                    .iter()
                    .filter(|c| self.holder(&c.id) == Holder::You)
                    .count();
                !all.is_empty() && mine * 2 > all.len()
            })
            .count()
    }

    /// A flag the player has, or a fact about them written as one:
    /// `trait:Careful`, `generation:3`, `family_name:2` (or `family_name:-2` for at most -2),
    /// `arc:pops_debt:3` (counter at least 3), `bond:robin:50` (or `bond:brody:-30` for at
    /// most -30), `holds:kim` (that corner), `book:known`, `districts:2`, `corners:3`, `children:1`, `child_age:16`, `pages:9`, `age:18`.
    pub fn has_flag(&self, f: &str) -> bool {
        if self.flags.iter().any(|x| x == f) {
            return true;
        }
        let mut parts = f.split(':');
        let (Some(kind), Some(a)) = (parts.next(), parts.next()) else {
            return false;
        };
        let b = parts.next();
        let num = |s: &str| s.parse::<i64>().ok();
        let at_least_or_most = |v: i64, n: i64| if n < 0 { v <= n } else { v >= n };
        match (kind, b) {
            ("trait", None) => self.has_trait(a),
            ("temper" | "from" | "street" | "power", None) => self.is_known_as(kind, a),
            ("book", None) => self.knows_the_book(),
            ("room", None) => self.owns(a),
            ("holds", None) => self.holder(a) == Holder::You,
            ("arc", Some(n)) => num(n).is_some_and(|n| self.arc(a) as i64 >= n),
            ("bond", Some(n)) => num(n).is_some_and(|n| at_least_or_most(self.bond(a) as i64, n)),
            (_, None) => {
                let Some(n) = num(a) else { return false };
                match kind {
                    "generation" => self.life.generation as i64 >= n,
                    "family_name" => at_least_or_most(self.life.family_name as i64, n),
                    "districts" => self.districts_held() as i64 >= n,
                    "corners" => self.corners as i64 >= n,
                    "children" => self.life.children.len() as i64 >= n,
                    "child_age" => self
                        .life
                        .children
                        .iter()
                        .any(|c| (self.life.year - date_at(c.born).year) as i64 >= n),
                    "pages" => self.pages.len() as i64 >= n,
                    "age" => self.life.age as i64 >= n,
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// A choice's hard gates: required and forbidden flags, and the trait it needs.
    fn choice_allowed(&self, c: &Choice) -> bool {
        c.requires.iter().all(|f| self.has_flag(f))
            && !c.lacks.iter().any(|f| self.has_flag(f))
            && c.needs_trait.as_ref().is_none_or(|t| self.has_trait(t))
    }

    /// Whether the player can pick this choice. On top of its flag and trait gates, a panic
    /// choice (one that costs Nerve) is locked while Nerve is under 20. Cash is checked apart
    /// (`cost`).
    pub fn choice_open(&self, c: &Choice) -> bool {
        let panic = c
            .effects
            .iter()
            .any(|e| matches!(e, PEffect::Nerve(n) if *n < 0));
        self.choice_allowed(c) && !(panic && self.life.nerve < PANIC_NERVE)
    }

    /// Which of a storylet's choices can be picked. Never all closed: when every choice is
    /// locked, the Nerve rule is waived, then every gate, so a card can always be answered.
    pub fn open_choices(&self, s: &Situation) -> Vec<bool> {
        let open: Vec<bool> = s.choices.iter().map(|c| self.choice_open(c)).collect();
        if open.iter().any(|o| *o) {
            return open;
        }
        let allowed: Vec<bool> = s.choices.iter().map(|c| self.choice_allowed(c)).collect();
        if allowed.iter().any(|o| *o) {
            return allowed;
        }
        vec![true; s.choices.len()]
    }

    /// Every gate on a storylet, old and new, at this tick. Weight is not a gate.
    pub fn storylet_open(&self, s: &Situation, tick: u64) -> bool {
        let d = date_at(tick);
        let year = d.year;
        let inside = self.in_prison();
        self.corners >= s.min_corners
            && s.holds
                .as_ref()
                .is_none_or(|c| self.holder(c) == Holder::You)
            && s.requires.iter().all(|f| self.has_flag(f))
            && !s.lacks.iter().any(|f| self.has_flag(f))
            // An old choice is first recalled by its echo; only then does it knock on the door.
            && !(self.life.echoes.iter()).any(|o| s.requires.contains(&o.flag))
            && (s.repeatable || !self.flags.contains(&format!("seen:{}", s.id)))
            && s.min_age.is_none_or(|a| self.life.age >= a)
            && s.max_age.is_none_or(|a| self.life.age <= a)
            && (s.stages.is_empty() || s.stages.contains(&self.life.stage))
            && s.min_year.is_none_or(|y| year >= y as i32)
            && s.max_year.is_none_or(|y| year <= y as i32)
            && (s.months.is_empty() || s.months.contains(&(d.month as u8)))
            && s.at_least.iter().all(|(st, n)| self.stat(*st) >= *n)
            && s.at_most.iter().all(|(st, n)| self.stat(*st) <= *n)
            && s.arc
                .as_ref()
                .is_none_or(|(id, step)| self.arc(id) == *step)
            // Inside, only prison storylets (those that require "inside") come up.
            && (!inside || s.requires.iter().any(|f| f == "inside"))
            && s.choices.iter().any(|c| self.choice_allowed(c))
    }

    /// Weeks to leave between two life cards: the ones still to come, spread over the years they
    /// have, a little denser at first. So the story neither burns out early nor falls silent.
    pub(crate) fn story_gap(&self, tick: u64) -> u64 {
        let year = date_at(tick).year;
        let (until, dense) = match self.life.stage {
            Stage::Childhood | Stage::LastChapter => return 0,
            Stage::CornerKid | Stage::Crew => (1986.max(year + 1), 40),
            Stage::Boss | Stage::Kingpin => (OLD_AGE_YEAR, 60),
        };
        let left = (life_events().iter())
            .filter(|s| {
                s.weight > 0
                    && !s.repeatable
                    && s.stages.contains(&self.life.stage)
                    && s.max_year.is_none_or(|y| year <= y as i32)
                    && s.requires.iter().all(|f| self.has_flag(f))
                    && !s.lacks.iter().any(|f| self.has_flag(f))
                    && !self.has_flag(&format!("seen:{}", s.id))
            })
            .count() as u64;
        let weeks = (until - year).max(0) as u64 * 52;
        (weeks * dense / 100 / left.max(1)).min(STORY_GAP_MOST)
    }

    /// The weekly draw, in three tiers so the story is never starved by filler: an arc beat that
    /// is ready (the heaviest first, so writers order beats by weight), then any other one-time
    /// life storylet, then everything else. The last two are weighted bags.
    /// In the last chapter only life storylets are drawn; under a regent, none.
    pub(crate) fn draw_storylet(&self, tick: u64, rng: &mut Rng) -> Option<String> {
        if self.life.regent.is_some() {
            return None;
        }
        let rested = |id: &str| {
            let last = self.life.answered.get(id);
            last.is_none_or(|t| tick >= t + COOLDOWN_WEEKS * TICKS_PER_WEEK)
        };
        let open = |s: &&Situation| {
            s.weight > 0
                && rested(&s.id)
                && self.storylet_open(s, tick)
                && !self.too_many_faces(s, tick)
        };
        // Between two beats of the life story, only what the street throws up by itself.
        let paced = tick < self.life.story_next;
        let quiet = tick >= self.last_situation + QUIET_WEEKS * TICKS_PER_WEEK;
        let life: Vec<&Situation> = life_events()
            .iter()
            .filter(|s| !paced || s.repeatable || s.requires.iter().any(|f| f == "inside"))
            .filter(|s| quiet || !s.id.starts_with("qy_"))
            .filter(open)
            .collect();
        // Reversed because `max_by_key` keeps the last of equals; the first listed should win.
        let beat = life
            .iter()
            .rev()
            .filter(|s| s.arc.is_some())
            .max_by_key(|s| s.weight);
        if let Some(s) = beat {
            return Some(s.id.clone());
        }
        let (mut bag, filler): (Vec<_>, Vec<_>) = life.into_iter().partition(|s| !s.repeatable);
        if bag.is_empty() {
            bag = filler;
            if self.life.stage != Stage::LastChapter {
                bag.extend(situations().iter().filter(open));
            }
        }
        let total: u32 = bag.iter().map(|s| s.weight).sum();
        if total == 0 {
            return None;
        }
        let mut roll = rng.range(1, total as i64) as u32;
        for s in bag {
            if roll <= s.weight {
                return Some(s.id.clone());
            }
            roll -= s.weight;
        }
        None
    }

    /// What stops the player acting now, if anything.
    pub fn blocked(&self) -> Option<GameError> {
        if self.campaign_over() {
            Some(GameError::CampaignOver)
        } else if self.in_prison() {
            Some(GameError::InPrison)
        } else if self.threat_at_door() {
            Some(GameError::AnswerFirst)
        } else {
            None
        }
    }

    // ── Two ways to let time run ──

    /// The energy that ending the week now would hand on to the next one.
    pub fn kept_energy(&self) -> u8 {
        if self.in_prison() || self.life.stage == Stage::LastChapter {
            return 0;
        }
        self.hustle.min(CARRY_MAX)
    }

    /// Whether there is any point in leaving town: not in the first weeks, when somebody needs
    /// them every day, not from a cell, not in old age, when a turn is a year, and not once it is
    /// over.
    pub fn can_leave(&self) -> bool {
        let settled = !matches!(self.life.stage, Stage::Childhood | Stage::LastChapter);
        settled && !self.in_prison() && !self.campaign_over()
    }

    /// The most turns one fast-forward passes.
    pub fn longest_skip(&self) -> u32 {
        if self.can_leave() {
            TRIP_MOST
        } else {
            CELL_MOST
        }
    }

    /// What reaches the pocket of a week's take. `cut` is the percent the crew has of it.
    pub(crate) fn till(&mut self, take: i64, cut: i64) -> i64 {
        let Some(gone) = &mut self.gone else {
            return take;
        };
        let got = take * AWAY_TAKE / 100;
        let net = |n: i64| n - n * cut / 100;
        gone.lost += net(take) - net(got);
        got
    }

    /// Out of town, small business finds the door shut: a line in the Ledger, once a week, and
    /// the card stays in the deck for another day. The story, and what follows from the player's
    /// own moves, finds them anywhere.
    pub(crate) fn missed(&mut self, tick: u64, id: &str) -> bool {
        let Some(gone) = &mut self.gone else {
            return false;
        };
        let told = std::mem::replace(&mut gone.told, true);
        let Some(s) = situation(id) else { return false };
        let small = s.weight <= SMALL_CARD
            && (s.repeatable || situations().iter().any(|o| o.id == id))
            && !s.id.starts_with("qy_");
        if small && !told {
            self.note(
                tick,
                tx(
                    format!("Somebody came by: {}. You were out of town.", s.title.en),
                    format!("On est passé te voir : {}. Tu étais au vert.", s.title.fr),
                ),
                Tone::Plain,
            );
        }
        small
    }

    // ── Changing the life ──

    pub(crate) fn headline(&mut self, score: u8, text: Text) {
        let text = self.says(&self.name_corner(text));
        self.life.headlines.push(Headline { score, text });
        // Biggest first; the earlier of two equal headlines stays ahead.
        self.life
            .headlines
            .sort_by_key(|h| std::cmp::Reverse(h.score));
        self.life.headlines.truncate(3);
    }

    fn first_year(&self, tick: u64) -> bool {
        date_at(tick).year <= START_YEAR
    }

    /// The new effects of the life campaign; called from `Player::apply`.
    pub(crate) fn life_effect(&mut self, tick: u64, e: &PEffect) {
        match e {
            PEffect::Health(n) => self.change_health(tick, *n),
            PEffect::Nerve(n) => self.life.nerve = clamp_stat(self.life.nerve, *n),
            PEffect::Heart(n) => self.life.heart = clamp_stat(self.life.heart, *n),
            PEffect::Arc(id, n) => {
                let c = self.life.arcs.entry(id.clone()).or_insert(0);
                *c = (*c as i16 + *n as i16).clamp(0, 255) as u8;
            }
            PEffect::Bond(id, n) => {
                let b = self.life.bonds.entry(id.clone()).or_insert(0);
                *b = (*b + n).clamp(-100, 100);
            }
            PEffect::Trait(name) => self.gain_trait(tick, name),
            PEffect::Prison(weeks) => self.sentence(tick, *weeks),
            PEffect::Death(cause) => self.die(tick, cause),
            PEffect::Child => self.have_child(tick),
            PEffect::Promote => {
                if self.life.promotion.is_none()
                    && let Some(next) = next_stage(self.life.stage)
                {
                    self.life.promotion = Some(next);
                }
            }
            PEffect::End(id) => self.set_ending(tick, id),
            _ => {}
        }
    }

    pub(crate) fn gain_trait(&mut self, tick: u64, name: &str) {
        if name.trim().is_empty() || self.has_trait(name) {
            return;
        }
        self.life.traits.push(name.to_owned());
        let text = tx(
            format!("People have started calling you {name}."),
            format!("On a commencé à te dire {}.", trait_fr(name)),
        );
        self.headline(2, text.clone());
        self.note(tick, text, Tone::Plain);
    }

    fn change_health(&mut self, tick: u64, n: i16) {
        let n = if n < 0 {
            (self.sway("skin", n.into()) * self.difficulty.harm() / 100).min(-1) as i16
        } else {
            n
        };
        self.life.health = clamp_stat(self.life.health, n);
        if self.life.health > 0 {
            return;
        }
        // On Easy, the first blow that should kill is a hospital stay.
        if self.difficulty == crate::Difficulty::Easy && !self.has_flag("close_call") {
            self.hospital(tick);
        } else {
            self.die(tick, "health");
        }
    }

    /// In the first year a lethal outcome is a hospital stay and a loss instead.
    fn hospital(&mut self, tick: u64) {
        self.life.health = self.life.health.max(15);
        self.cash -= self.cash / 4;
        if !self.flags.iter().any(|f| f == "close_call") {
            self.flags.push("close_call".into());
        }
        self.note(
            tick,
            tx(
                "You wake up stitched at County General. The doctors say you were lucky. The bill took a quarter of your cash.",
                "Tu te réveilles recousu[|e] à l'hôpital du comté. Les médecins disent que tu as eu de la chance. La facture a pris un quart de ton argent.",
            ),
            Tone::Bad,
        );
    }

    fn die(&mut self, tick: u64, cause: &str) {
        if self.first_year(tick) {
            self.hospital(tick);
            return;
        }
        self.life.health = 0;
        if self.life.fallen.is_none() {
            self.life.fallen = Some(Fall::Death(cause.to_owned()));
        }
    }

    fn sentence(&mut self, tick: u64, weeks: u16) {
        if weeks == 0 {
            return;
        }
        if self.first_year(tick) {
            self.note(
                tick,
                tx(
                    "Booked, printed and let go by morning. The desk sergeant says next time is different.",
                    "Fiché[|e], photographié[|e], relâché[|e] au matin. Le sergent dit que la prochaine fois, ce sera autre chose.",
                ),
                Tone::Bad,
            );
            return;
        }
        if weeks >= LIFE_SENTENCE_WEEKS {
            if self.life.fallen.is_none() {
                self.life.fallen = Some(Fall::Sentence(weeks));
            }
            return;
        }
        let until = tick + weeks as u64 * TICKS_PER_WEEK;
        self.life.prison_until = Some(self.life.prison_until.map_or(until, |u| u.max(until)));
        if !self.flags.iter().any(|f| f == "inside") {
            self.flags.push("inside".into());
        }
        let text = tx(
            format!("Sentenced: {weeks} weeks inside."),
            format!("Condamné[|e] : {weeks} semaines derrière les barreaux."),
        );
        self.headline(5, text.clone());
        self.note(tick, text, Tone::Bad);
    }

    fn release(&mut self, tick: u64) {
        self.life.prison_until = None;
        self.flags.retain(|f| f != "inside");
        let text = tx(
            "Released. The gate closes behind you and the street looks smaller.",
            "Libéré[|e]. La grille se referme derrière toi et la rue paraît plus petite.",
        );
        self.headline(3, text.clone());
        self.note(tick, text, Tone::Good);
    }

    fn have_child(&mut self, tick: u64) {
        let n = self.life.children.len() + (self.life.generation as usize - 1) * 5;
        let first = CHILD_NAMES[n % CHILD_NAMES.len()];
        let name = match self.name.split_whitespace().nth(1) {
            Some(_) => format!(
                "{first} {}",
                self.name.split_whitespace().last().unwrap_or_default()
            ),
            None => first.to_owned(),
        };
        self.life.children.push(Child {
            name: name.clone(),
            born: tick,
        });
        let text = tx(
            format!("A child is born: {name}."),
            format!("Un enfant est né : {name}."),
        );
        self.headline(4, text.clone());
        self.note(tick, text, Tone::Good);
    }

    pub(crate) fn set_ending(&mut self, tick: u64, id: &str) {
        if self.life.ending.is_some() {
            return;
        }
        self.life.ending = Some(id.to_owned());
        self.life.ended = Some(tick);
        self.close_echoes();
        self.life.stage = Stage::LastChapter;
        self.life.promotion = None;
        self.situation = None;
        let title = ending(id).map_or_else(|| tx(id, id), |e| e.title.clone());
        self.note(
            tick,
            tx(
                format!("THE LAST EDITION: {}.", title.en),
                format!("LA DERNIÈRE ÉDITION : {}.", title.fr),
            ),
            Tone::Plain,
        );
    }

    /// The first ending in `list` whose gates fit, highest priority first.
    pub fn pick_ending<'a>(&self, list: &'a [Ending], early: bool) -> Option<&'a Ending> {
        let mut fits: Vec<&Ending> = list
            .iter()
            .filter(|e| e.early == early)
            .filter(|e| e.requires.iter().all(|f| self.has_flag(f)))
            .filter(|e| !e.lacks.iter().any(|f| self.has_flag(f)))
            .filter(|e| e.stages.is_empty() || e.stages.contains(&self.life.stage))
            .filter(|e| e.at_least.iter().all(|(s, n)| self.stat(*s) >= *n))
            .filter(|e| e.at_most.iter().all(|(s, n)| self.stat(*s) <= *n))
            .collect();
        // Stable: of two endings with the same priority, the one listed first wins.
        fits.sort_by_key(|e| std::cmp::Reverse(e.priority));
        fits.first().copied()
    }

    /// Ends the campaign with the best-fitting ending from `list`, or the built-in fallback.
    pub(crate) fn finish_with(&mut self, tick: u64, list: &[Ending], early: bool) {
        let id = self.pick_ending(list, early).map_or_else(
            || {
                if early {
                    FALLBACK_EARLY_ENDING.to_owned()
                } else {
                    FALLBACK_ENDING.to_owned()
                }
            },
            |e| e.id.clone(),
        );
        self.set_ending(tick, &id);
    }

    // ── The year and the stages ──

    fn year_mark(&self, year: i32) -> YearMark {
        YearMark {
            year,
            cash: self.cash,
            respect: self.respect,
            corners: self.corners,
            crew: self.crew.iter().map(|c| c.name.clone()).collect(),
        }
    }

    /// Brings saves from before the life campaign into it.
    pub(crate) fn start_life(&mut self, tick: u64) {
        if self.life.year != 0 {
            return;
        }
        let year = date_at(tick).year;
        self.life.year = year;
        self.life.age = (START_AGE as i32 + (year - START_YEAR)).clamp(0, 255) as u8;
        if self.life.year_mark.is_none() {
            self.life.year_mark = Some(self.year_mark(year));
        }
    }

    /// Everything a week's end does to a life. `rng` decides natural death in old age.
    pub(crate) fn life_week(&mut self, tick: u64, rng: &mut Rng) {
        self.start_life(tick);
        if self.campaign_over() || self.life.fallen.is_some() {
            return;
        }
        match self.life.prison_until {
            Some(until) => {
                self.life.health = clamp_stat(self.life.health, -1).max(1);
                self.life.nerve = clamp_stat(self.life.nerve, -2);
                if tick >= until {
                    self.release(tick);
                }
            }
            // Rest heals the young; past 50 only care does (laying low, storylets).
            None if self.life.age < 50 => self.life.health = clamp_stat(self.life.health, 1),
            None => {}
        }
        while date_at(tick).year > self.life.year {
            self.close_year(tick);
            self.life.year += 1;
            self.life.year_mark = Some(self.year_mark(self.life.year));
            self.birthday(tick, rng);
            if self.life.year >= OLD_AGE_YEAR && self.life.stage != Stage::LastChapter {
                self.grow_old(tick);
            }
            if self.life.fallen.is_some() {
                return;
            }
        }
        self.stage_check(tick);
        if let Some(r) = self.life.regent.clone()
            && self.life.age >= COMING_OF_AGE
        {
            self.end_regency(tick, &r);
        }
    }

    fn close_year(&mut self, tick: u64) {
        let year = self.life.year;
        let m = self
            .life
            .year_mark
            .take()
            .unwrap_or_else(|| self.year_mark(year));
        let crew: Vec<String> = self.crew.iter().map(|c| c.name.clone()).collect();
        let report = YearReport {
            year,
            tick,
            age: self.life.age,
            headlines: std::mem::take(&mut self.life.headlines)
                .into_iter()
                .map(|h| h.text)
                .collect(),
            cash: self.cash - m.cash,
            respect: (self.respect - m.respect) as i64,
            corners: self.corners as i64 - m.corners as i64,
            joined: crew
                .iter()
                .filter(|n| !m.crew.contains(n))
                .cloned()
                .collect(),
            lost: m
                .crew
                .iter()
                .filter(|n| !crew.contains(n))
                .cloned()
                .collect(),
            goal: stage_goal(self.life.stage),
        };
        self.life.years.push(report);
        self.note(
            tick,
            tx(
                format!("The Year in the Ledger: {year} is in the paper."),
                format!("L'année dans le Ledger : {year} est dans le journal."),
            ),
            Tone::Plain,
        );
    }

    /// A year older: stats drift, the body ages, and from 60 old age can take you.
    fn birthday(&mut self, tick: u64, rng: &mut Rng) {
        self.life.age = self.life.age.saturating_add(1);
        let age = self.life.age;
        self.life.nerve = toward(self.life.nerve, 50, 5);
        self.life.heart = toward(self.life.heart, 50, 2);
        self.heat = self.heat.saturating_sub(5);
        let body: i16 = match age {
            0..30 => 5,
            30..=50 => -1,
            _ => -(1 + (age as i16 - 50) / 5),
        };
        self.life.health = clamp_stat(self.life.health, body);
        if age < OLD_AGE_DEATH {
            // Ageing alone never kills before 60.
            self.life.health = self.life.health.max(1);
        }
        self.note(
            tick,
            tx(
                format!("Happy birthday: you are {age}."),
                format!("Joyeux anniversaire : tu as {age} ans."),
            ),
            Tone::Plain,
        );
        if self.life.health == 0 {
            self.die(tick, "health");
        } else if age >= OLD_AGE_DEATH {
            // From 60, a chance each year that rises with age and falls with health.
            let chance = (age as i64 - 55) + (60 - self.life.health as i64).max(0) / 2;
            if age >= OLDEST || rng.range(1, 100) <= chance {
                self.die(tick, "old_age");
            }
        }
    }

    fn grow_old(&mut self, tick: u64) {
        self.life.stage = Stage::LastChapter;
        self.life.promotion = None;
        let text = tx(
            format!(
                "{}: the last chapter. You are {} now, and the years go faster.",
                self.life.year, self.life.age
            ),
            format!(
                "{} : le dernier chapitre. Tu as {} ans, et les années filent plus vite.",
                self.life.year, self.life.age
            ),
        );
        self.headline(5, text.clone());
        self.note(tick, text, Tone::Plain);
    }

    /// Offers the next stage when the doc's condition is met (Childhood ends on its own).
    fn stage_check(&mut self, tick: u64) {
        if self.in_prison() || self.life.promotion.is_some() {
            return;
        }
        let earned = match self.life.stage {
            Stage::Childhood => {
                if tick.saturating_sub(self.joined) >= CHILDHOOD_WEEKS * TICKS_PER_WEEK {
                    self.life.stage = Stage::CornerKid;
                    let text = tx(
                        "Childhood is over. The corner knows your name now.",
                        "L'enfance est finie. Le coin connaît ton nom maintenant.",
                    );
                    self.headline(4, text.clone());
                    self.note(tick, text, Tone::Plain);
                }
                false
            }
            Stage::CornerKid => self.respect >= 40 && self.corners >= 3 && self.life.age >= 18,
            Stage::Crew => self.districts_held() >= 2 && self.respect >= 60,
            Stage::Boss => self.empire.crowned || self.has_flag("beat_power"),
            Stage::Kingpin | Stage::LastChapter => false,
        };
        if (earned || self.years_say_so()) && self.life.declined.is_none_or(|y| y < self.life.year)
        {
            self.life.promotion = next_stage(self.life.stage);
        }
    }

    /// Time moves a life on too: past these years the next stage is offered without the turf.
    fn years_say_so(&self) -> bool {
        let by = match self.life.stage {
            Stage::CornerKid => 1984,
            Stage::Crew => 1987,
            Stage::Boss => 1994,
            Stage::Childhood | Stage::Kingpin | Stage::LastChapter => return false,
        };
        self.life.year >= by
    }

    /// Why the next stage is on offer, for its card: earned on the street, or come with the years.
    pub fn offer_line(&self) -> Text {
        if self.corners >= 3 {
            tx(
                "You've outgrown what you have. Going up means more ground, more money, and people who want both.",
                "Tu es à l'étroit dans ce que tu as. Monter, c'est plus de terrain, plus d'argent, et des gens qui veulent les deux.",
            )
        } else {
            tx(
                "You don't hold much of the street. But the others are gone or tired, and people have started asking what you think. That counts too.",
                "Tu ne tiens presque rien de la rue. Mais les autres sont partis ou fatigués, et on commence à te demander ton avis. Ça compte aussi.",
            )
        }
    }

    pub(crate) fn accept_promotion(&mut self, tick: u64) -> Result<Entry, GameError> {
        let stage = self.life.promotion.take().ok_or(GameError::NoPromotion)?;
        self.life.stage = stage;
        self.life.declined = None;
        self.life.story_next = tick;
        let name = stage_name(stage);
        let text = tx(
            format!("You turn the page. {}.", name.en),
            format!("Tu tournes la page. {}.", name.fr),
        );
        self.headline(5, text.clone());
        self.note(tick, text, Tone::Good);
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    pub(crate) fn decline_promotion(&mut self, tick: u64) -> Result<Entry, GameError> {
        self.life.promotion.take().ok_or(GameError::NoPromotion)?;
        self.life.declined = Some(self.life.year.max(date_at(tick).year));
        self.note(
            tick,
            tx(
                "You turned it down. The block is enough, for now.",
                "Tu as refusé. Le quartier suffit, pour l'instant.",
            ),
            Tone::Plain,
        );
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    // ── Succession and the end of a life ──

    fn summary(&self) -> Text {
        let level = &self.title().name;
        tx(
            format!(
                "{}: {} corners, ${}, Respect {}.",
                level.en, self.corners, self.cash, self.respect
            ),
            format!(
                "{} : {} coins, {} $, respect {}.",
                level.fr, self.corners, self.cash, self.respect
            ),
        )
    }

    fn forebear(&self, year: i32, end: Fall) -> Forebear {
        Forebear {
            name: self.name.clone(),
            nickname: self.nickname.clone(),
            born: year - self.life.age as i32,
            from: self.life.took_over,
            to: year,
            end,
            summary: self.says(&self.summary()),
        }
    }

    /// How far a crew member can be trusted: their loyalty, moved by their cast Bond.
    fn crew_bond(&self, m: &CrewMember) -> i16 {
        (m.loyalty as i16 + self.bond(&cast_id(&m.name))).clamp(-100, 100)
    }

    /// Who takes over (doc §5): a child of 14+, Robin, a protégé, then a young child under a regent.
    fn heir_plan(&self, tick: u64) -> Option<Plan> {
        let year = date_at(tick).year;
        let eldest = self
            .life
            .children
            .iter()
            .max_by_key(|c| (c.age(tick), std::cmp::Reverse(c.born)));
        if let Some(c) = eldest.filter(|c| c.age(tick) >= HEIR_MIN_AGE) {
            return Some(Plan {
                kind: HeirKind::Child,
                name: c.name.clone(),
                age: c.age(tick),
                regent: None,
            });
        }
        let robin_age = self.robin_age(year);
        if robin_age >= HEIR_MIN_AGE
            && self.bond("robin") >= 0
            && !["robin_dead", "robin_straight", "robin_took_over"]
                .iter()
                .any(|f| self.has_flag(f))
        {
            let surname = self.name.split_whitespace().nth(1).map(|_| {
                self.name
                    .split_whitespace()
                    .last()
                    .unwrap_or_default()
                    .to_owned()
            });
            return Some(Plan {
                kind: HeirKind::Robin,
                name: surname.map_or("Robin".into(), |s| format!("Robin {s}")),
                age: robin_age,
                regent: None,
            });
        }
        let protege = self
            .crew
            .iter()
            .filter(|m| {
                self.crew_bond(m) >= 60
                    && cast_id(&m.name) != "robin"
                    && !self.has_flag(&format!("betrayed:{}", cast_id(&m.name)))
            })
            .max_by_key(|m| self.crew_bond(m));
        if let Some(m) = protege {
            return Some(Plan {
                kind: HeirKind::Protege,
                name: m.name.clone(),
                age: self.life.age.saturating_sub(4).max(18),
                regent: None,
            });
        }
        let c = eldest?;
        let regent = self.crew.iter().max_by_key(|m| m.loyalty).map_or_else(
            || Regent {
                name: "your mother".into(),
                loyalty: 70,
            },
            |m| Regent {
                name: m.name.clone(),
                loyalty: m.loyalty,
            },
        );
        Some(Plan {
            kind: HeirKind::YoungChild,
            name: c.name.clone(),
            age: c.age(tick),
            regent: Some(regent),
        })
    }

    /// Settles a life that just ended: an heir takes over, or the campaign ends.
    /// In the last chapter, death and retirement close the story with a full ending and the heir
    /// is only named; after a life sentence the heir still plays on.
    pub(crate) fn settle_fall(&mut self, tick: u64, list: &[Ending]) {
        let Some(fall) = self.life.fallen.take() else {
            return;
        };
        let year = date_at(tick).year;
        match &fall {
            Fall::Death(_) => self.flags.push("died".into()),
            Fall::Sentence(_) => self.flags.push("inside_for_life".into()),
            Fall::Retired => self.flags.push("retired".into()),
        }
        if matches!(fall, Fall::Death(_)) && self.life.age < 21 {
            self.flags.push("died_young".into());
        }
        let plan = self.heir_plan(tick);
        let plays_on = matches!(fall, Fall::Sentence(_)) && plan.is_some();
        if self.life.stage == Stage::LastChapter && !plays_on {
            let forebear = self.forebear(year, fall.clone());
            self.finish_with(tick, list, false);
            if let Some(plan) = plan {
                self.life.succession = Some(Succession {
                    tick,
                    forebear: forebear.clone(),
                    heir: plan.name,
                    kind: plan.kind,
                    age: plan.age,
                    regent: plan.regent.map(|r| r.name),
                    regency_weeks: 0,
                    cash_before: self.cash,
                    cash: self.cash / 2,
                    respect: self.respect / 2,
                    enemies: Vec::new(),
                    corners_kept: 0,
                    corners_lost: 0,
                    inside: matches!(fall, Fall::Sentence(_)),
                    took_over: false,
                });
            }
            self.life.lineage.push(forebear);
            return;
        }
        match plan {
            Some(plan) => self.succeed(tick, fall, plan),
            None => self.finish_with(tick, list, true),
        }
    }

    fn succeed(&mut self, tick: u64, fall: Fall, plan: Plan) {
        let year = date_at(tick).year;
        let inside = matches!(fall, Fall::Sentence(_));
        let forebear = self.forebear(year, fall);
        // Corners guarded by a loyal crew member (two each) stay; the rest fall open.
        let guards = self
            .crew
            .iter()
            .filter(|m| self.crew_bond(m) >= 50 && m.name != plan.name)
            .count() as u32;
        let kept = (guards * 2).min(self.corners);
        let lost = self.corners - kept;
        for _ in 0..lost {
            self.lose_corner(Some(Holder::Open));
        }
        let cash_before = self.cash;
        self.cash = self.cash * if inside { 30 } else { 50 } / 100;
        self.respect = (self.respect / 2 + self.life.family_name as i32 * 5).max(0);
        // Family keep their Bond, friends start at half, the three worst enemies stay at half.
        let mut enemies: Vec<(String, i16)> = self
            .life
            .bonds
            .iter()
            .filter(|(id, b)| **b < 0 && !FAMILY.contains(&id.as_str()))
            .map(|(id, b)| (id.clone(), *b))
            .collect();
        enemies.sort_by_key(|(_, b)| *b);
        enemies.truncate(3);
        for e in &mut enemies {
            e.1 /= 2;
        }
        let mut bonds: BTreeMap<String, i16> = self
            .life
            .bonds
            .iter()
            .filter_map(|(id, b)| {
                if FAMILY.contains(&id.as_str()) {
                    Some((id.clone(), *b))
                } else if *b > 0 {
                    Some((id.clone(), *b / 2))
                } else {
                    None
                }
            })
            .collect();
        bonds.extend(enemies.iter().cloned());
        if plan.kind == HeirKind::Robin {
            bonds.remove("robin");
            self.crew.retain(|m| cast_id(&m.name) != "robin");
            self.flags.push("robin_took_over".into());
        }
        bonds.remove(&cast_id(&plan.name));
        self.life.bonds = bonds;
        self.crew.retain(|m| m.name != plan.name);
        for m in &mut self.crew {
            m.loyalty /= 2;
        }
        self.life.traits.truncate(1);
        self.name = plan.name.clone();
        self.nickname = String::new();
        self.life.age = plan.age;
        self.life.health = 80;
        self.life.nerve = 60;
        self.life.heart = 50;
        self.life.prison_until = None;
        self.life.children.clear();
        self.life.generation += 1;
        self.life.lineage.push(forebear.clone());
        self.life.took_over = year;
        self.life.promotion = None;
        self.life.declined = None;
        self.life.regent = plan.regent.clone();
        self.flags
            .retain(|f| f != "heir" && f != "married" && !PERSONAL.contains(&f.as_str()));
        self.flags.push("heir".into());
        self.drop_echoes();
        self.foe_inherits(tick, &forebear.name);
        self.path_inherits(tick);
        if inside {
            self.flags.push("forebear_inside".into());
        }
        self.empire_inherits();
        self.law_inherits();
        self.threat = None;
        self.situation = match plan.regent {
            Some(_) => None,
            None => situation("he_name").map(|s| s.id.clone()),
        };
        self.hustle = self.hustle_max();
        self.life.succession = Some(Succession {
            tick,
            forebear,
            heir: plan.name.clone(),
            kind: plan.kind,
            age: plan.age,
            regent: plan.regent.map(|r| r.name),
            regency_weeks: 0,
            cash_before,
            cash: self.cash,
            respect: self.respect,
            enemies,
            corners_kept: kept,
            corners_lost: lost,
            inside,
            took_over: true,
        });
        let name = plan.name;
        self.note(
            tick,
            tx(
                format!("THE NAME CARRIES ON. {name} takes over."),
                format!("LE NOM CONTINUE. {name} prend la suite."),
            ),
            Tone::Plain,
        );
    }

    /// The young heir comes of age; the regent's loyalty decides how much survived.
    fn end_regency(&mut self, tick: u64, r: &Regent) {
        self.life.regent = None;
        let share = r.loyalty.clamp(30, 100) as i64;
        self.cash = self.cash * share / 100;
        if !self.flags.iter().any(|f| f == "heir_steward") {
            self.flags.push("heir_steward".into());
        }
        let age = self.life.age;
        self.note(
            tick,
            tx(
                format!(
                    "You are {age}. {} hands you the keys. The books are short.",
                    r.name
                ),
                format!(
                    "Tu as {age} ans. {} te rend les clés. Les comptes ne tombent pas juste.",
                    r.name
                ),
            ),
            Tone::Plain,
        );
        if self.situation.is_none() {
            self.situation = situation("he_steward")
                .or_else(|| situation("he_name"))
                .map(|s| s.id.clone());
        }
    }
}

/// What a fast-forward watches to know when to stop.
struct Watch {
    warned: bool,
    heat: u8,
    health: u8,
    inside: bool,
    threat: bool,
    corners: u32,
}

impl World {
    fn life_rng(&self, id: &str) -> Rng {
        Rng::for_tick(self.seed ^ fnv(id) ^ 0x11FE, self.tick)
    }

    /// Plays out the rest of the week, then the week's end for the player's life.
    pub(crate) fn play_week(&mut self, id: &str) -> Result<(), GameError> {
        let left = TICKS_PER_WEEK - self.tick % TICKS_PER_WEEK;
        for _ in 0..left {
            self.tick();
        }
        let tick = self.tick;
        let mut rng = self.life_rng(id);
        self.player_mut(id)?.life_week(tick, &mut rng);
        self.settle(id)
    }

    /// After any move: a life that ended passes to the heir or ends the campaign, and a
    /// regent runs things (weeks go by on their own) until a young heir comes of age.
    pub(crate) fn settle(&mut self, id: &str) -> Result<(), GameError> {
        let tick = self.tick;
        let p = self.player_mut(id)?;
        p.settle_fall(tick, endings());
        if p.life.regent.is_some() {
            // The regent watches the till.
            p.gone = None;
        }
        let mut weeks = 0u32;
        while self
            .player(id)
            .is_some_and(|p| p.life.regent.is_some() && !p.campaign_over())
            && weeks < 52 * 20
        {
            self.player_mut(id)?.situation = None;
            let left = TICKS_PER_WEEK - self.tick % TICKS_PER_WEEK;
            for _ in 0..left {
                self.tick();
            }
            let tick = self.tick;
            let mut rng = self.life_rng(id);
            let p = self.player_mut(id)?;
            p.threat = None;
            p.life_week(tick, &mut rng);
            p.settle_fall(tick, endings());
            weeks += 1;
        }
        if weeks > 0
            && let Some(s) = self.player_mut(id)?.life.succession.as_mut()
        {
            s.regency_weeks += weeks;
            s.age = s.age.max(COMING_OF_AGE);
        }
        Ok(())
    }

    /// Plays out a whole year: the turn of the last chapter. Stops early if the life ends.
    pub fn end_year(&mut self, id: &str) -> Result<Entry, GameError> {
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        if p.campaign_over() {
            return Err(GameError::CampaignOver);
        }
        if p.life.stage != Stage::LastChapter {
            return Err(GameError::NotLastChapter);
        }
        if p.threat_at_door() {
            return Err(GameError::AnswerFirst);
        }
        self.play_year(id)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        p.hustle = p.hustle_max();
        if p.campaign_over() {
            return Ok(p.ledger.last().cloned().expect("just written"));
        }
        p.note(
            tick,
            tx(
                "Another year goes by on Laundry Row.",
                "Une année de plus passe rue des Laveries.",
            ),
            Tone::Plain,
        );
        Ok(p.ledger.last().cloned().expect("just written"))
    }

    fn play_year(&mut self, id: &str) -> Result<(), GameError> {
        let year = crate::calendar::date_at(self.tick).year;
        for _ in 0..60 {
            self.play_week(id)?;
            let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
            if p.campaign_over()
                || p.life.stage != Stage::LastChapter
                || date_at(self.tick).year != year
            {
                break;
            }
        }
        Ok(())
    }

    /// Retires the old character: the story ends with its full ending. Last chapter only.
    pub fn retire(&mut self, id: &str) -> Result<Entry, GameError> {
        let p = self.player_mut(id)?;
        if p.campaign_over() {
            return Err(GameError::CampaignOver);
        }
        if p.life.stage != Stage::LastChapter {
            return Err(GameError::NotLastChapter);
        }
        p.life.fallen = Some(Fall::Retired);
        self.settle(id)?;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        Ok(p.ledger.last().cloned().expect("just written"))
    }

    pub fn accept_promotion(&mut self, id: &str) -> Result<Entry, GameError> {
        let tick = self.tick;
        let p = self.player_mut(id)?;
        if p.campaign_over() {
            return Err(GameError::CampaignOver);
        }
        p.accept_promotion(tick)
    }

    pub fn decline_promotion(&mut self, id: &str) -> Result<Entry, GameError> {
        let tick = self.tick;
        let p = self.player_mut(id)?;
        if p.campaign_over() {
            return Err(GameError::CampaignOver);
        }
        p.decline_promotion(tick)
    }

    /// The succession screen has been shown.
    pub fn clear_succession(&mut self, id: &str) -> Result<(), GameError> {
        self.player_mut(id)?.life.succession = None;
        Ok(())
    }

    /// Skips turns (weeks, or years in the last chapter) until something needs the player: a
    /// storylet or a threat at the door, a new warning, a truck in trouble, a promotion offer, a
    /// succession, an ending, Heat crossing 80, Health under 40, a release from prison, a lost
    /// corner, or news of a city. Birthdays and small business pass; they are in the Ledger.
    /// Returns the turns skipped; 0 if something already waits.
    ///
    /// A player who can leave town is away for those weeks: heat falls, bodies mend faster, but
    /// the till runs light, respect slips and no energy is carried over.
    pub fn fast_forward(&mut self, id: &str, max_weeks: u32) -> Result<u32, GameError> {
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
        if p.situation.is_some() || p.life.promotion.is_some() || p.life.succession.is_some() {
            return Ok(0);
        }
        let (cash, heat) = (p.cash, p.heat as i64);
        let (respect, health) = (p.respect as i64, p.life.health as i64);
        let mut skip = Skip {
            gone: p.can_leave(),
            ..Skip::default()
        };
        while skip.turns < max_weeks {
            let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
            let w = Watch {
                warned: p.foe_warned(),
                heat: p.heat,
                health: p.life.health,
                inside: p.in_prison(),
                threat: p.threat.is_some(),
                corners: p.corners,
            };
            let old = p.life.stage == Stage::LastChapter;
            let alarm = self.empire_alarm(id);
            let p = self.player_mut(id)?;
            if skip.gone {
                p.gone = Some(Gone::default());
                p.heat = p.heat.saturating_sub(AWAY_COOL);
                p.life.health = (p.life.health + AWAY_HEAL).min(100);
                p.respect -= AWAY_RESPECT.min(p.respect.max(0));
            } else if p.heat > 60 {
                p.heat -= 12;
            }
            if old {
                self.play_year(id)?;
            } else {
                self.play_week(id)?;
            }
            skip.turns += 1;
            let now = self.empire_alarm(id);
            let p = self.player_mut(id)?;
            p.hustle = p.hustle_max();
            skip.lost += p.gone.take().map_or(0, |g| g.lost);
            skip.weeks.push(WeekAway {
                cash: p.cash - cash,
                heat: p.heat as i64 - heat,
            });
            let crossed = |a: u8, b: u8, line: u8| a < line && b >= line;
            let stop = p.situation.is_some()
                || p.run_waits()
                || p.life.promotion.is_some()
                || p.life.succession.is_some()
                || p.campaign_over()
                || (p.threat.is_some() && !w.threat)
                || (p.foe_warned() && !w.warned)
                || crossed(w.heat, p.heat, 80)
                || (w.health >= 40 && p.life.health < 40)
                || w.inside != p.in_prison()
                || old != (p.life.stage == Stage::LastChapter)
                || p.corners < w.corners
                || (now.0 && !alarm.0)
                || (now.1 && !alarm.1)
                || (now.2 && !alarm.2)
                || now.3 < alarm.3;
            if stop {
                break;
            }
        }
        let tick = self.tick;
        let p = self.player_mut(id)?;
        skip.cash = p.cash - cash;
        skip.heat = p.heat as i64 - heat;
        skip.respect = p.respect as i64 - respect;
        skip.health = p.life.health as i64 - health;
        let (turns, lost) = (skip.turns, skip.lost);
        if skip.gone && !p.campaign_over() && p.life.succession.is_none() {
            p.note(
                tick,
                tx(
                    format!("Back on the block. Weeks out of town: {turns}. Never collected: ${lost}."),
                    format!(
                        "De retour dans le quartier. Semaines au vert : {turns}. Jamais encaissé : {lost} $."
                    ),
                ),
                Tone::Plain,
            );
        }
        p.life.skip = Some(skip);
        Ok(turns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Later;

    const ID: &str = "p-life-test";
    const WEEKS_PER_YEAR: u64 = 52;

    fn world() -> World {
        let mut w = crate::starting_world(11).expect("data files are valid");
        let city = w.cities[0].id.clone();
        w.join(ID, "Rosa Vance", "", &city).expect("joins");
        w.players[0].situation = None;
        w
    }

    fn p(w: &World) -> &Player {
        &w.players[0]
    }

    fn pm(w: &mut World) -> &mut Player {
        &mut w.players[0]
    }

    /// Moves the clock to the first tick of a year without playing it.
    fn jump_to(w: &mut World, year: i32) {
        // A life nobody has played yet starts in the year we land in.
        let now = w.tick;
        for p in w.players.iter_mut().filter(|p| p.joined == now) {
            p.life.year = 0;
            p.life.year_mark = None;
        }
        while date_at(w.tick).year < year {
            w.tick += TICKS_PER_WEEK;
        }
        w.tick -= w.tick % TICKS_PER_WEEK;
    }

    fn choice(effects: Vec<PEffect>) -> Choice {
        Choice {
            label: tx("Go", "Vas-y"),
            hint: tx("", ""),
            result: tx("Done.", "Fait."),
            effects,
            later: Vec::<Later>::new(),
            play: None,
            lost: None,
            flags: Vec::new(),
            next: None,
            faces: Vec::new(),
            cost: 0,
            requires: Vec::new(),
            lacks: Vec::new(),
            needs_trait: None,
        }
    }

    fn storylet(id: &str) -> Situation {
        Situation {
            id: id.into(),
            speaker: None,
            title: tx("T", "T"),
            body: tx("B", "B"),
            choices: vec![choice(Vec::new())],
            weight: 5,
            requires: Vec::new(),
            min_corners: 0,
            holds: None,
            repeatable: false,
            min_age: None,
            max_age: None,
            stages: Vec::new(),
            min_year: None,
            max_year: None,
            months: Vec::new(),
            lacks: Vec::new(),
            at_least: Vec::new(),
            at_most: Vec::new(),
            arc: None,
        }
    }

    fn ending_of(id: &str, early: bool, priority: i32) -> Ending {
        Ending {
            id: id.into(),
            title: tx(id, id),
            body: tx("", ""),
            epilogue: Vec::new(),
            early,
            priority,
            requires: Vec::new(),
            lacks: Vec::new(),
            stages: Vec::new(),
            at_least: Vec::new(),
            at_most: Vec::new(),
        }
    }

    #[test]
    fn old_saves_load_with_a_fresh_life() {
        let old = r#"(id: "player-test-0001", name: "Kid", nickname: "", city: "philly",
            cash: 40, heat: 5, respect: 0, standing: 0, hustle: 3, corners: 0, crew: [],
            flags: [], ledger: [], scheduled: [], situation: None, joined: 0,
            last_situation: 0, actions: 0)"#;
        let p: Player = ron::from_str(old).unwrap();
        assert_eq!(p.life, Life::default());
        assert_eq!((p.life.age, p.life.health, p.life.generation), (16, 80, 1));
        let partial: Life = ron::from_str("(age: 30)").unwrap();
        assert_eq!((partial.age, partial.health), (30, 80));
        let back: Player = ron::from_str(&ron::to_string(&p).unwrap()).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn new_effects_change_the_life() {
        let mut w = world();
        jump_to(&mut w, 1982);
        let t = w.tick;
        let pl = pm(&mut w);
        pl.apply(
            t,
            &[
                PEffect::Health(50),
                PEffect::Nerve(-100),
                PEffect::Heart(7),
                PEffect::Arc("robin".into(), 1),
                PEffect::Arc("robin".into(), 1),
                PEffect::Bond("brody".into(), -150),
                PEffect::Trait("Careful".into()),
                PEffect::Trait("Careful".into()),
                PEffect::Child,
                PEffect::Promote,
            ],
        );
        assert_eq!(pl.life.health, 100);
        assert_eq!(pl.life.nerve, 0);
        assert_eq!(pl.life.heart, 57);
        assert_eq!(pl.arc("robin"), 2);
        assert_eq!(pl.bond("brody"), -100);
        assert_eq!(pl.life.traits, vec!["Careful".to_string()]);
        assert!(
            pl.ledger
                .iter()
                .any(|e| e.text.en.contains("calling you Careful"))
        );
        assert_eq!(pl.life.children.len(), 1);
        assert_eq!(pl.life.children[0].name, "Jordan Vance");
        assert!(pl.has_flag("children:1"));
        assert_eq!(pl.life.promotion, Some(Stage::CornerKid));
        pl.apply(t, &[PEffect::End("the_saint".into())]);
        assert_eq!(pl.life.ending.as_deref(), Some("the_saint"));
        assert_eq!(pl.life.stage, Stage::LastChapter);
    }

    #[test]
    fn nobody_dies_or_goes_down_in_the_first_year() {
        let mut w = world();
        pm(&mut w).cash = 400;
        pm(&mut w).apply(0, &[PEffect::Death("shot".into()), PEffect::Prison(600)]);
        let pl = p(&w);
        assert!(pl.life.fallen.is_none());
        assert!(pl.life.health > 0);
        assert_eq!(pl.cash, 300);
        assert!(!pl.in_prison());
        pm(&mut w).apply(0, &[PEffect::Health(-200)]);
        assert!(p(&w).life.fallen.is_none());
    }

    #[test]
    fn storylets_check_every_gate() {
        let mut w = world();
        jump_to(&mut w, 1983);
        let t = w.tick; // January 1983
        let pl = pm(&mut w);
        pl.life.age = 19;
        pl.life.stage = Stage::Crew;
        let mut s = storylet("gate");
        s.min_age = Some(18);
        s.max_age = Some(20);
        s.stages = vec![Stage::Crew, Stage::Boss];
        s.min_year = Some(1982);
        s.max_year = Some(1984);
        s.months = vec![1, 2];
        s.lacks = vec!["snitched".into()];
        s.at_least = vec![(Stat::Health, 50)];
        s.at_most = vec![(Stat::Heat, 60)];
        s.arc = Some(("pops_debt".into(), 1));
        assert!(!pl.storylet_open(&s, t), "arc not at step 1 yet");
        pl.apply(t, &[PEffect::Arc("pops_debt".into(), 1)]);
        assert!(pl.storylet_open(&s, t));
        let summer = t + 26 * TICKS_PER_WEEK;
        assert!(!pl.storylet_open(&s, summer), "wrong month");
        pl.flags.push("snitched".into());
        assert!(!pl.storylet_open(&s, t), "lacks");
        pl.flags.clear();
        pl.life.age = 21;
        assert!(!pl.storylet_open(&s, t), "too old");
        pl.life.age = 19;
        pl.life.stage = Stage::CornerKid;
        assert!(!pl.storylet_open(&s, t), "wrong stage");
        pl.life.stage = Stage::Crew;
        pl.heat = 70;
        assert!(!pl.storylet_open(&s, t), "too hot");
        pl.heat = 10;
        pl.life.prison_until = Some(t + 100);
        assert!(!pl.storylet_open(&s, t), "inside, only prison storylets");
        s.requires = vec!["inside".into()];
        pl.flags.push("inside".into());
        assert!(pl.storylet_open(&s, t));
    }

    #[test]
    fn facts_read_as_flags() {
        let mut w = world();
        let pl = pm(&mut w);
        pl.life.generation = 3;
        pl.life.family_name = 2;
        pl.life.bonds.insert("brody".into(), -40);
        pl.life.arcs.insert("robin".into(), 2);
        pl.life.traits.push("Bookish".into());
        assert!(pl.has_flag("generation:3") && !pl.has_flag("generation:4"));
        assert!(pl.has_flag("family_name:2") && !pl.has_flag("family_name:-1"));
        assert!(pl.has_flag("bond:brody:-30") && !pl.has_flag("bond:brody:10"));
        assert!(pl.has_flag("arc:robin:2") && !pl.has_flag("arc:robin:3"));
        assert!(pl.has_flag("trait:bookish"));
        assert!(!pl.has_flag("nonsense:x:y"));
    }

    #[test]
    fn choices_are_gated_and_closed_ones_rejected() {
        let mut w = world();
        let pl = pm(&mut w);
        let mut c = choice(vec![PEffect::Nerve(-5)]);
        assert!(pl.choice_open(&c));
        pl.life.nerve = 10;
        assert!(!pl.choice_open(&c), "panic choice locked under 20 Nerve");
        pl.life.nerve = 60;
        c.requires = vec!["claimed_stoop".into()];
        assert!(!pl.choice_open(&c));
        pl.flags.push("claimed_stoop".into());
        assert!(pl.choice_open(&c));
        c.lacks = vec!["claimed_stoop".into()];
        assert!(!pl.choice_open(&c));
        c.lacks.clear();
        c.needs_trait = Some("Charmer".into());
        assert!(!pl.choice_open(&c));
        pl.life.traits.push("Charmer".into());
        assert!(pl.choice_open(&c));

        // A card with every choice closed still opens one.
        let mut s = storylet("x");
        let mut locked = choice(Vec::new());
        locked.requires = vec!["never".into()];
        s.choices = vec![locked.clone(), choice(Vec::new())];
        assert_eq!(pl.open_choices(&s), vec![false, true]);
        s.choices = vec![locked.clone(), locked];
        assert_eq!(pl.open_choices(&s), vec![true, true]);
    }

    #[test]
    fn choosing_applies_effects_and_rejects_a_closed_choice() {
        let mut w = world();
        deadly(&mut w);
        let t = w.tick;
        let mut s = storylet("beat");
        let mut locked = choice(Vec::new());
        locked.needs_trait = Some("Charmer".into());
        let mut fatal = choice(vec![PEffect::Death("shot".into())]);
        fatal.next = Some("never".into());
        let mut kind = choice(vec![PEffect::Arc("robin".into(), 1)]);
        kind.flags = vec!["family_name+1".into(), "kept_promise".into()];
        s.choices = vec![locked, kind, fatal];
        let pl = pm(&mut w);
        assert_eq!(pl.resolve(t, &s, 0, true), Err(GameError::ChoiceClosed));
        assert_eq!(pl.resolve(t, &s, 9, true), Err(GameError::NoSuchChoice));
        pl.resolve(t, &s, 1, true).unwrap();
        assert_eq!((pl.arc("robin"), pl.life.family_name), (1, 1));
        assert!(pl.has_flag("kept_promise") && !pl.has_flag("family_name+1"));
        assert!(!pl.storylet_open(&s, t), "seen once, never again");
        pl.resolve(t, &s, 2, true).unwrap();
        assert_eq!(pl.situation, None, "a life that ended has no next scene");
        w.settle(ID).unwrap();
        assert_eq!(p(&w).life.generation, 2);
        pm(&mut w).life.ending = Some("x".into());
        assert_eq!(
            pm(&mut w).resolve(t, &s, 1, true),
            Err(GameError::CampaignOver)
        );
    }

    #[test]
    fn life_storylets_join_the_draw_and_are_found_by_id() {
        let w = world();
        // No life storylet data in this checkout: the old catalog still draws, by the same gates.
        let pl = p(&w);
        let mut rng = Rng::for_tick(1, 1);
        let drawn = pl.draw_storylet(0, &mut rng);
        if let Some(id) = drawn {
            assert!(situation(&id).is_some());
        }
        for s in life_events() {
            assert!(situation(&s.id).is_some());
        }
    }

    #[test]
    fn a_birthday_each_new_year_and_a_year_in_the_ledger() {
        let mut w = world();
        pm(&mut w).cash = 100;
        let mut weeks = 0;
        while date_at(w.tick).year == 1980 {
            pm(&mut w).situation = None;
            pm(&mut w).threat = None;
            w.end_week(ID).unwrap();
            weeks += 1;
        }
        assert!((52..=53).contains(&weeks));
        let pl = p(&w);
        assert_eq!(pl.life.age, 17);
        assert_eq!(pl.life.year, 1981);
        assert_eq!(pl.life.years.len(), 1);
        let y = &pl.life.years[0];
        assert_eq!(y.year, 1980);
        assert_eq!(y.age, 16);
        assert!(y.headlines.len() <= 3);
        assert!(!y.goal.en.is_empty() && !y.goal.fr.is_empty());
        assert!(pl.ledger.iter().any(|e| e.text.en.contains("you are 17")));
        // Childhood ended on its own after ten weeks.
        assert!(pl.life.stage >= Stage::CornerKid);
    }

    #[test]
    fn promotions_are_offered_then_accepted_or_declined() {
        let mut w = world();
        jump_to(&mut w, 1982);
        let t = w.tick;
        let pl = pm(&mut w);
        pl.start_life(t);
        pl.life.stage = Stage::CornerKid;
        pl.life.age = 18;
        pl.respect = 45;
        for c in corners()
            .iter()
            .take(3)
            .map(|c| c.id.clone())
            .collect::<Vec<_>>()
        {
            if let Some(s) = pl.hood.iter_mut().find(|s| s.id == c) {
                s.holder = Holder::You;
            }
        }
        pl.corners = 3;
        pl.stage_check(t);
        assert_eq!(pl.life.promotion, Some(Stage::Crew));
        w.decline_promotion(ID).unwrap();
        assert_eq!(p(&w).life.promotion, None);
        pm(&mut w).stage_check(t);
        assert_eq!(p(&w).life.promotion, None, "not again this year");
        assert_eq!(w.accept_promotion(ID), Err(GameError::NoPromotion));
        pm(&mut w).life.year += 1;
        pm(&mut w).stage_check(t);
        w.accept_promotion(ID).unwrap();
        assert_eq!(p(&w).life.stage, Stage::Crew);
    }

    #[test]
    fn prison_blocks_actions_but_weeks_go_on() {
        let mut w = world();
        jump_to(&mut w, 1982);
        let t = w.tick;
        pm(&mut w).apply(t, &[PEffect::Prison(3)]);
        assert!(p(&w).in_prison());
        assert_eq!(
            w.act(ID, crate::Act::LayLow).unwrap_err(),
            GameError::InPrison
        );
        for _ in 0..3 {
            pm(&mut w).situation = None;
            w.end_week(ID).unwrap();
        }
        assert!(!p(&w).in_prison());
        assert!(!p(&w).flags.contains(&"inside".to_string()));
        assert!(w.act(ID, crate::Act::LayLow).is_ok());
    }

    #[test]
    fn low_health_only_lets_you_rest() {
        let mut w = world();
        pm(&mut w).life.health = 20;
        assert_eq!(w.act(ID, crate::Act::Dice).unwrap_err(), GameError::TooHurt);
        assert!(w.act(ID, crate::Act::LayLow).is_ok());
    }

    fn deadly(w: &mut World) {
        jump_to(w, 1996);
        let t = w.tick;
        pm(w).start_life(t);
        pm(w).life.stage = Stage::Crew;
    }

    #[test]
    fn a_child_of_fourteen_takes_over_the_same_player() {
        let mut w = world();
        deadly(&mut w);
        let t = w.tick;
        let pl = pm(&mut w);
        pl.cash = 1000;
        pl.respect = 60;
        pl.life.family_name = 1;
        pl.life.traits = vec!["Cold".into(), "Greedy".into()];
        pl.life.children.push(Child {
            name: "Jordan Vance".into(),
            born: t.saturating_sub(15 * 1252),
        });
        pl.life.bonds = [
            ("mom".to_string(), 40),
            ("deacon".to_string(), 40),
            ("brody".to_string(), -80),
            ("hale".to_string(), -60),
            ("odell".to_string(), -50),
            ("dutch".to_string(), -10),
        ]
        .into_iter()
        .collect();
        pl.apply(t, &[PEffect::Death("shot".into())]);
        w.settle(ID).unwrap();
        let pl = p(&w);
        assert_eq!(pl.id, ID);
        assert_eq!(pl.name, "Jordan Vance");
        assert_eq!(pl.cash, 500);
        assert_eq!(pl.respect, 35);
        assert_eq!(pl.life.generation, 2);
        assert_eq!(pl.life.family_name, 1);
        assert_eq!(pl.life.lineage.len(), 1);
        assert_eq!(pl.life.lineage[0].name, "Rosa Vance");
        assert_eq!(pl.life.traits, vec!["Cold".to_string()]);
        assert_eq!(pl.bond("mom"), 40);
        assert_eq!(pl.bond("deacon"), 20);
        assert_eq!(pl.bond("brody"), -40);
        assert_eq!(
            pl.bond("dutch"),
            0,
            "only the three worst enemies carry over"
        );
        let s = pl.life.succession.as_ref().expect("succession screen");
        assert_eq!(s.kind, HeirKind::Child);
        assert_eq!(s.enemies.len(), 3);
        assert!(s.took_over);
        assert!(!pl.campaign_over());
        w.clear_succession(ID).unwrap();
        assert!(p(&w).life.succession.is_none());
    }

    #[test]
    fn robin_then_a_protege_then_a_regent() {
        // Robin, after a life sentence: only the stash (30%) passes.
        let mut w = world();
        deadly(&mut w);
        let t = w.tick;
        pm(&mut w).cash = 1000;
        pm(&mut w).apply(t, &[PEffect::Prison(LIFE_SENTENCE_WEEKS)]);
        w.settle(ID).unwrap();
        let s = p(&w).life.succession.clone().unwrap();
        assert_eq!((s.kind, s.inside, p(&w).cash), (HeirKind::Robin, true, 300));
        assert!(p(&w).has_flag("forebear_inside"));

        // A protégé when Robin is out of it.
        let mut w = world();
        deadly(&mut w);
        let t = w.tick;
        pm(&mut w).flags.push("robin_straight".into());
        pm(&mut w).apply(t, &[PEffect::Recruit("Deacon".into())]);
        pm(&mut w).apply(t, &[PEffect::Death("shot".into())]);
        w.settle(ID).unwrap();
        assert_eq!(
            p(&w).life.succession.as_ref().unwrap().kind,
            HeirKind::Protege
        );
        assert_eq!(p(&w).name, "Deacon");
        assert!(p(&w).crew.iter().all(|m| m.name != "Deacon"));

        // A young child: the regent runs things until they turn 16.
        let mut w = world();
        deadly(&mut w);
        let t = w.tick;
        pm(&mut w).flags.push("robin_straight".into());
        pm(&mut w).apply(t, &[PEffect::Child]);
        let born = pm(&mut w).life.children[0].born;
        pm(&mut w).life.children[0].born = born.saturating_sub(13 * 1252);
        pm(&mut w).apply(t, &[PEffect::Death("shot".into())]);
        w.settle(ID).unwrap();
        let pl = p(&w);
        let s = pl.life.succession.as_ref().unwrap();
        assert_eq!(s.kind, HeirKind::YoungChild);
        assert!(s.regency_weeks > 0);
        assert!(pl.life.regent.is_none());
        assert!(pl.life.age >= COMING_OF_AGE);
        assert!(pl.has_flag("heir_steward"));
    }

    #[test]
    fn no_heir_ends_the_campaign_early() {
        let mut w = world();
        jump_to(&mut w, 1981); // Robin is 13: too young.
        let t = w.tick;
        pm(&mut w).start_life(t);
        pm(&mut w).apply(t, &[PEffect::Death("shot".into())]);
        w.settle(ID).unwrap();
        let pl = p(&w);
        let end = ending(pl.life.ending.as_deref().unwrap()).unwrap();
        assert!(end.early, "{}", end.id);
        assert!(pl.has_flag("died") && pl.has_flag("died_young"));
        assert!(ending(FALLBACK_EARLY_ENDING).is_some_and(|e| e.early));
        assert_eq!(w.end_week(ID).unwrap_err(), GameError::CampaignOver);
        assert_eq!(
            w.act(ID, crate::Act::LayLow).unwrap_err(),
            GameError::CampaignOver
        );
        assert_eq!(w.fast_forward(ID, 5).unwrap_err(), GameError::CampaignOver);
    }

    #[test]
    fn endings_are_picked_by_priority_and_gates() {
        let mut w = world();
        let pl = pm(&mut w);
        pl.life.stage = Stage::LastChapter;
        pl.life.heart = 85;
        let mut saint = ending_of("saint", false, 10);
        saint.at_least = vec![(Stat::Heart, 80)];
        let mut crown = ending_of("crown", false, 20);
        crown.at_most = vec![(Stat::Heart, 20)];
        let mut book = ending_of("book", false, 30);
        book.requires = vec!["published".into()];
        let mut kingpin = ending_of("kingpin", false, 40);
        kingpin.stages = vec![Stage::Kingpin];
        let mut witness = ending_of("witness", false, 50);
        witness.lacks = vec!["loyal_to_the_end".into()];
        let young = ending_of("gone_too_young", true, 99);
        let plain = ending_of("plain", false, 0);
        pl.flags.push("loyal_to_the_end".into());
        let list = vec![
            plain.clone(),
            saint,
            crown,
            book,
            kingpin,
            witness,
            young.clone(),
        ];
        assert_eq!(pl.pick_ending(&list, false).unwrap().id, "saint");
        pl.flags.push("published".into());
        assert_eq!(pl.pick_ending(&list, false).unwrap().id, "book");
        assert_eq!(pl.pick_ending(&list, true).unwrap().id, "gone_too_young");
        pl.life.heart = 50;
        pl.flags.retain(|f| f != "published");
        assert_eq!(pl.pick_ending(&list, false).unwrap().id, "plain");
        assert!(pl.pick_ending(&[young], false).is_none());
        pl.finish_with(0, &[], false);
        assert_eq!(pl.life.ending.as_deref(), Some(FALLBACK_ENDING));
    }

    #[test]
    fn old_age_is_played_a_year_at_a_time_until_death() {
        let mut w = world();
        jump_to(&mut w, 2004);
        let t = w.tick;
        pm(&mut w).start_life(t);
        pm(&mut w).life.stage = Stage::Kingpin;
        assert_eq!(w.end_year(ID).unwrap_err(), GameError::NotLastChapter);
        let mut turns = 0;
        while p(&w).life.stage != Stage::LastChapter {
            pm(&mut w).situation = None;
            w.end_week(ID).unwrap();
            turns += 1;
        }
        assert!(turns <= 53);
        assert_eq!(date_at(w.tick).year, 2005);
        assert_eq!(p(&w).life.age, 41);
        // Each turn is now a year, through end_year or end_week.
        pm(&mut w).flags.push("robin_straight".into());
        let mut years = 0;
        while !p(&w).campaign_over() && years < 60 {
            pm(&mut w).situation = None;
            let before = date_at(w.tick).year;
            if years % 2 == 0 {
                w.end_year(ID).unwrap();
            } else {
                w.end_week(ID).unwrap();
            }
            if !p(&w).campaign_over() {
                assert_eq!(date_at(w.tick).year, before + 1);
            }
            years += 1;
        }
        let pl = p(&w);
        assert!(pl.campaign_over(), "old age always ends the story");
        let age = pl.life.lineage.last().map_or(0, |f| f.to - f.born);
        assert!(
            (OLD_AGE_DEATH as i32..=OLDEST as i32 + 1).contains(&age),
            "died at {age}"
        );
        assert!(pl.has_flag("died"));
        assert!(
            !ending(pl.life.ending.as_deref().unwrap()).unwrap().early,
            "a full ending in the last chapter"
        );
    }

    #[test]
    fn a_life_sentence_in_old_age_hands_the_last_chapter_to_the_heir() {
        let mut w = world();
        jump_to(&mut w, 2010);
        let t = w.tick;
        let pl = pm(&mut w);
        pl.start_life(t);
        pl.life.stage = Stage::LastChapter;
        pl.flags.extend(["married".into(), "kept_promise".into()]);
        pl.crew
            .push(CrewMember::new("Robin", crate::Trait::Loyal, 60));
        pl.apply(t, &[PEffect::Prison(LIFE_SENTENCE_WEEKS)]);
        w.settle(ID).unwrap();
        let pl = p(&w);
        assert!(!pl.campaign_over());
        assert_eq!(
            (pl.name.as_str(), pl.life.stage),
            ("Robin Vance", Stage::LastChapter)
        );
        assert!(pl.crew.is_empty(), "Robin no longer works for Robin");
        assert!(pl.has_flag("heir") && pl.has_flag("kept_promise"));
        assert!(!pl.has_flag("married"));
    }

    /// Reckless, random, playing to win, and passive.
    const STYLES: u64 = 4;

    /// Tallies from one simulated life.
    #[derive(Default)]
    struct Tally {
        cards: u32,
        seen: std::collections::BTreeSet<String>,
        turns: u32,
        weeks: u64,
        years: i32,
        generation: u32,
        ending: String,
        stage: Option<Stage>,
        broke: std::collections::BTreeSet<String>,
        /// How often each card came up, and the heat at each turn's end.
        times: std::collections::BTreeMap<String, u32>,
        heat: Vec<u8>,
        /// Old choices that came back, and those left for the last page.
        echoed: std::collections::BTreeSet<String>,
        afterword: usize,
        /// Each New Year: cash, the weekly take the player keeps, corners held.
        purse: std::collections::BTreeMap<i32, (i64, i64, u32)>,
        /// Corners taken from the player.
        lost: usize,
        /// Most cash ever at hand.
        peak: i64,
        /// The longest wait between two cards in weekly turns, in weeks, and the year it ended.
        quiet: (u64, i32),
        /// The rival: beats, how each feud ended and after how many years, and the longest wait
        /// between two beats while one was on, in weeks.
        foe_beats: u32,
        feuds: Vec<(crate::Feud, i32)>,
        foe_wait: u64,
        /// Corners the rival took in person.
        foe_took: u32,
        /// Goals finished: districts and crews.
        goals: usize,
        /// The empire: wars started, cities won and lost, the most held at once, and the years of
        /// the first city and of the road from ocean to ocean.
        wars: u32,
        won: u32,
        fell: u32,
        most: usize,
        first: Option<i32>,
        coast: Option<i32>,
        /// How cities were lost, and attacks held off.
        causes: BTreeMap<&'static str, u32>,
        empire_take: BTreeMap<i32, (i64, usize)>,
        /// The Law: raids at the door, raids that landed, lawyers, and cash gone to all of it.
        law: BTreeMap<&'static str, i64>,
        /// Times out of town.
        trips: u32,
        /// The back room: the week each step was bought.
        room: BTreeMap<u8, u64>,
        /// The week each level was reached in the first life, from level 1 on.
        levels: Vec<u64>,
    }

    /// Walks into the gang's places: takes the next one when the fight is on, robs one otherwise.
    /// Counts the visits, and the ones that went well.
    fn visit(w: &mut World, careful: bool) -> (u32, u32) {
        use crate::{Approach, BOSS_ROOM, Door};
        let (mut n, mut ok) = (0, 0);
        for _ in 0..2 {
            let (pl, t) = (p(w), w.table());
            let fight = pl.empire.war.as_ref().map(|w| w.city.clone());
            let city = fight.clone().unwrap_or_else(|| pl.city.clone());
            if fight.is_none() && (pl.heat > 35 || n > 0) {
                break;
            }
            let best = (0..=BOSS_ROOM)
                .flat_map(|s| [Approach::Force, Approach::Pay, Approach::Talk].map(|a| (s, a)))
                .filter_map(|(s, a)| {
                    let id = format!("{city}#{s}");
                    let o = t.street_odds(pl, &id, a)?;
                    let worth = o.chance >= if careful { 55 } else { 0 };
                    let fine = o.block.is_none() && worth && o.cash * 4 <= pl.cash;
                    fine.then_some((o.chance, id, a, o.door))
                })
                .max_by_key(|o| o.0);
            let Some((_, id, a, door)) = best else { break };
            let (front, loot) = (p(w).empire.war.as_ref().map(|w| w.front), p(w).cash);
            if w.take_corner(ID, &id, a).is_ok() {
                n += 1;
                ok += u32::from(match door {
                    Door::Rob => p(w).cash > loot,
                    _ => p(w).empire.war.as_ref().map(|w| w.front) > front,
                });
            }
        }
        (n, ok)
    }

    /// A decent pair of hands robs one more place, when the streets are quiet: the bag is worth
    /// about the odds, now and then one stash too many (measured on heist.js).
    fn rob_by_hand(w: &mut World, rng: &mut Rng, careful: bool) {
        use crate::{Approach, Door, Game, Played};
        if !careful || p(w).heat > 30 || p(w).empire.war.is_some() {
            return;
        }
        let act = crate::Act::TakeCorner;
        let open = (0..4).find_map(|slot| {
            let id = format!("{}#{slot}", p(w).city);
            let o = w.table().street_odds(p(w), &id, Approach::Force)?;
            (o.door == Door::Rob && o.block.is_none()).then_some(id)
        });
        let Some(id) = open else { return };
        let Ok(Some(o)) = w.play_open(ID, act, &id, Approach::Force) else {
            return;
        };
        let Game::Heist(job) = o.game else {
            panic!("robbing {id} deals its own game")
        };
        let played = Played {
            seed: o.seed,
            bag: (i64::from(job.odds) + rng.range(-10, 50)) as u8,
            seen: rng.range(1, 3) as u8,
            caught: rng.range(1, 8) == 1,
            ..Played::default()
        };
        w.play_act(ID, act, &id, Approach::Force, &played).unwrap();
    }

    /// Takes down what is on the Law's wall before it is full: with money when it is small change,
    /// with a good talker, with the lock pick when it gets urgent.
    fn tend_wall(w: &mut World, careful: bool, law: &mut BTreeMap<&'static str, i64>) {
        use crate::Answer;
        let pl = p(w);
        let urgent = pl.case_left() <= 1;
        *law.entry("most cards").or_default() =
            (pl.law.board.len() as i64).max(law.get("most cards").copied().unwrap_or(0));
        let down = pl.blocked().is_some() || pl.life.health < HURT_HEALTH;
        if !careful || pl.law.board.len() < 2 || down {
            return;
        }
        let best = (pl.law.board.iter())
            .flat_map(|e| pl.case_ways(e, w.tick).into_iter().map(|x| (e.id, x)))
            .filter(|(_, x)| x.block.is_none())
            .filter(|(_, x)| match x.answer {
                Answer::Pay => x.cash * if urgent { 2 } else { 8 } <= pl.cash,
                Answer::Talk => x.chance >= if urgent { 40 } else { 55 },
                Answer::Steal => urgent && x.chance >= 50,
                Answer::Fall | Answer::Cut => urgent && pl.crew.len() > 4,
            })
            .max_by_key(|(_, x)| i64::from(x.chance) - x.cash * 100 / pl.cash.max(1));
        let Some((id, way)) = best else { return };
        let who = pl
            .fall_guys()
            .first()
            .map_or(String::new(), |m| m.name.clone());
        w.answer_case(ID, id, way.answer, &who).unwrap();
        *law.entry("answers").or_default() += 1;
        *law.entry("paid for cards").or_default() += way.cash;
    }

    /// A careful player pays the bail of the ones the police took. `visit` sends a sensible team.
    fn mind_the_crew(w: &mut World, careful: bool) {
        if careful && p(w).bail_cost().is_some_and(|c| p(w).cash > c * 4) {
            w.spend(ID, crate::Spend::Bail, "").unwrap();
        }
    }

    /// Runs the cities for a week: carefully, or by throwing dice.
    fn rule(w: &mut World, rng: &mut Rng, careful: bool) -> bool {
        use crate::{Order, Plan, Policy, Table};
        if !p(w).empire_open() {
            return false;
        }
        if careful && let Some(i) = w.table().attack().cloned() {
            let _ = w.order(ID, Order::DigIn { city: i.city });
        }
        for h in p(w).empire.holds.clone() {
            let policy = match h.grip {
                _ if !careful => Policy::ALL[rng.range(0, 2) as usize],
                0..=45 => Policy::Protect,
                _ if h.chief.as_ref().is_some_and(|c| c.loyalty < 45) => Policy::Protect,
                46..=75 => h.policy,
                _ => Policy::Squeeze,
            };
            if policy != h.policy && (careful || rng.range(1, 20) == 1) {
                let city = h.city.clone();
                let _ = w.order(ID, Order::Rule { city, policy });
            }
            for slot in 0..4 {
                let cost = w.table().grow_cost(p(w), &h.city, slot);
                if careful && cost.is_some_and(|c| p(w).cash > c * 5) {
                    let city = h.city.clone();
                    let _ = w.order(ID, Order::Grow { city, slot });
                }
            }
            if h.chief.is_none()
                && let Some(m) = p(w).crew.iter().find(|m| m.up()).cloned()
            {
                let _ = w.order(
                    ID,
                    Order::Chief {
                        city: h.city,
                        name: m.name,
                    },
                );
            }
        }
        if p(w).empire.war.is_some() {
            if p(w).cash > w.table().push_cost(p(w)) * 4 {
                let _ = w.order(ID, Order::Push);
            }
            return false;
        }
        let pl = p(w);
        let t: Table = w.table();
        let mut best: Option<(i64, Order)> = None;
        for c in t.targets(pl) {
            let road = t.on_the_road(&c.id);
            for m in pl.crew.iter().filter(|m| m.up()) {
                for plan in Plan::ALL {
                    let Some(f) = t.forecast(pl, &c.id, plan, m) else {
                        continue;
                    };
                    let score = if careful {
                        f.pace * 100 + c.income / 50 + i64::from(road) * 2_000
                    } else {
                        rng.range(0, 1_000)
                    };
                    if (careful
                        && (f.pace < if road { 0 } else { 5 }
                            || pl.cash < f.cost * 3 / 2
                            || pl.crew.len() < 3))
                        || best.as_ref().is_some_and(|b| b.0 >= score)
                    {
                        continue;
                    }
                    let (city, lead) = (c.id.clone(), m.name.clone());
                    best = Some((score, Order::War { city, plan, lead }));
                }
            }
        }
        best.is_some_and(|(_, o)| w.order(ID, o).is_ok())
    }

    /// What a sensible player buys with the week's money: a lawyer against a raid, a doctor for the
    /// hurt, one safehouse, then fronts, keeping enough aside for the next story card.
    fn spend_sensibly(w: &mut World) {
        use crate::{Spend, Upgrade};
        let _ = w.spend(ID, Spend::Lawyer, "");
        let _ = w.spend(ID, Spend::Doctor, "");
        for s in p(w).hood.clone() {
            let safe = p(w)
                .hood
                .iter()
                .any(|s| s.upgrade == Some(Upgrade::Safehouse));
            let what = if safe { Spend::Front } else { Spend::Safehouse };
            if p(w).corners >= 2
                && (p(w).spend_cost(what, &s.id)).is_some_and(|c| p(w).cash >= c * 2)
            {
                let _ = w.spend(ID, what, &s.id);
            }
        }
    }

    /// Plays one life from the First Night to its ending, with random open choices and actions.
    fn careless_life(seed: u64, mode: crate::Difficulty) -> Tally {
        let time = std::env::var("TIME").unwrap_or_default();
        let time = time.as_str();
        let mut w = crate::starting_world(seed).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Rosa Vance", "", &city).unwrap();
        pm(&mut w).difficulty = mode;
        let mut rng = Rng::for_tick(seed, 99);
        let mut t = Tally::default();
        let mut last_card = w.tick;
        let mut last_beat = (0, w.tick);
        let mut heirs = 1;
        let mut feud = (crate::Feud::Ahead, 0);
        while !p(&w).campaign_over() {
            if let Some(n) = &p(&w).nemesis {
                let open = n.feud == crate::Feud::On && !p(&w).in_prison() && n.truce.is_none();
                let same = heirs == p(&w).life.generation && n.beats == last_beat.0;
                if !open || !same {
                    heirs = p(&w).life.generation;
                    let fresh = n.beats.checked_sub(last_beat.0).unwrap_or(n.beats);
                    t.foe_beats += fresh;
                    last_beat = (n.beats, w.tick);
                }
                let wait = (w.tick - last_beat.1) / TICKS_PER_WEEK;
                assert!(wait <= 60, "seed {seed}: the rival forgot, {n:?}");
                t.foe_wait = t.foe_wait.max(wait);
                let year = date_at(w.tick).year;
                if n.feud != feud.0 {
                    if feud.0 == crate::Feud::On {
                        t.feuds.push((n.feud, year - feud.1));
                    }
                    feud = (n.feud, year);
                }
            }
            t.turns += 1;
            assert!(t.turns < 3_000, "seed {seed} never ends");
            let mut chain = 0;
            // Prison, a regent's years and old age keep their own time.
            let slow = p(&w).in_prison()
                || p(&w).life.regent.is_some()
                || p(&w).life.stage == Stage::LastChapter;
            if p(&w).situation.is_some() || slow {
                last_card = w.tick;
            }
            let quiet = (w.tick - last_card) / TICKS_PER_WEEK;
            t.quiet = t.quiet.max((quiet, date_at(w.tick).year));
            while let Some(id) = p(&w).situation.clone() {
                chain += 1;
                assert!(chain < 20, "seed {seed}: {id} loops");
                let s = situation(&id).unwrap_or_else(|| panic!("no storylet {id}"));
                let pl = p(&w);
                assert!(
                    s.choices.iter().any(|c| pl.choice_allowed(c)),
                    "seed {seed}: every choice of {id} is closed"
                );
                let open = pl.open_choices(s);
                let can: Vec<usize> = (0..open.len())
                    .filter(|i| open[*i] && s.choices[*i].cost <= pl.cash)
                    .collect();
                t.cards += 1;
                t.seen.insert(id.clone());
                *t.times.entry(id.clone()).or_default() += 1;
                if can.is_empty() {
                    // Never a dead end, but nothing affordable: remember it, and find the money.
                    t.broke.insert(id);
                    pm(&mut w).cash += 10_000;
                    continue;
                }
                let i = can[rng.range(0, can.len() as i64 - 1) as usize];
                let (held, had) = (p(&w).corners, p(&w).cash);
                w.choose(ID, &id, i).unwrap();
                if id == crate::RAID_DOOR || id == crate::CASE_DOOR {
                    let inside = i64::from(p(&w).in_prison());
                    *t.law.entry("deals").or_default() += inside;
                    *t.law.entry("raids").or_default() += 1;
                    *t.law.entry("cash").or_default() += had - p(&w).cash;
                    *t.law.entry("corners").or_default() += i64::from(held - p(&w).corners);
                }
                if id.starts_with("foe_") {
                    t.foe_took += held.saturating_sub(p(&w).corners);
                }
            }
            if p(&w).campaign_over() {
                break;
            }
            let weeks = (w.tick - p(&w).joined) / TICKS_PER_WEEK;
            if p(&w).life.generation == 1 {
                t.levels.resize(p(&w).level(), weeks);
            }
            if let Some((level, two)) = p(&w).power_offer(w.tick) {
                let id = &two[(seed as usize + level) % 2].id;
                w.pick_power(ID, id).unwrap();
            }
            if p(&w).life.promotion.is_some() {
                if rng.range(1, 4) == 1 {
                    w.decline_promotion(ID).unwrap();
                } else {
                    w.accept_promotion(ID).unwrap();
                }
            }
            w.clear_succession(ID).unwrap();
            let year = date_at(w.tick).year;
            let (cash, take, held) = (p(&w).cash, p(&w).weekly_net(), p(&w).corners);
            t.purse.entry(year).or_insert((cash, take, held));
            t.peak = t.peak.max(cash);
            let mine = |w: &World| -> Vec<String> {
                (p(w).hood.iter())
                    .filter(|s| s.holder == crate::Holder::You)
                    .map(|s| s.id.clone())
                    .collect()
            };
            if seed % STYLES == 2 {
                spend_sensibly(&mut w);
                if p(&w).cash > 1_000 {
                    let _ = w.foe_move(ID, crate::FoeMove::TurnMan);
                }
                let _ = w.foe_move(ID, crate::FoeMove::HitMoney);
            }
            // Whoever plays the block at all furnishes the room, with a little left over.
            let next = p(&w).room_next();
            let price = next.first().map(|n| n.price(mode));
            if seed % STYLES != 3 && price.is_some_and(|c| p(&w).cash >= c + c / 4) {
                let pick = &next[seed as usize / 4 % next.len()];
                if w.buy_thing(ID, &pick.id).is_ok() {
                    t.room.insert(pick.step, w.tick / TICKS_PER_WEEK);
                }
            }
            let before = mine(&w);
            let (cities, was) = (p(&w).empire.holds.len(), w.tick);
            t.empire_take
                .entry(year)
                .or_insert((p(&w).empire.take, cities));
            if seed % STYLES == 2 || (seed % STYLES == 1 && rng.range(1, 6) == 1) {
                t.wars += u32::from(rule(&mut w, &mut rng, seed % STYLES == 2));
                let (n, ok) = visit(&mut w, seed % STYLES == 2);
                tend_wall(&mut w, seed % STYLES == 2, &mut t.law);
                mind_the_crew(&mut w, seed % STYLES == 2);
                (0..i32::from(seed % STYLES == 2))
                    .for_each(|_| crate::runs::tests::haul(&mut w, ID));
                *t.causes.entry("visits").or_default() += n;
                *t.causes.entry("visits that went well").or_default() += ok;
                rob_by_hand(&mut w, &mut rng, seed % STYLES == 2);
            }
            // A quarter of the lives are reckless, a quarter random, a quarter play to win, and the
            // last only answer cards.
            for _ in 0..if seed % STYLES == 3 { 0 } else { 3 } {
                let hot = p(&w).heat > 50;
                let act = match seed % STYLES {
                    0 => [crate::Act::TakeCorner, crate::Act::Dice][rng.range(0, 1) as usize],
                    1 => crate::Act::ALL[rng.range(0, 4) as usize],
                    _ if hot => crate::Act::LayLow,
                    _ if p(&w).crew.len() < 4 && p(&w).can_recruit() => crate::Act::Recruit,
                    _ if p(&w).crew.is_empty() => crate::Act::Dice,
                    _ => crate::Act::TakeCorner,
                };
                let _ = w.act(ID, act);
            }
            if p(&w).life.stage != Stage::LastChapter {
                t.stage = t.stage.max(Some(p(&w).life.stage));
            }
            t.heat.push(p(&w).heat);
            t.echoed.extend(p(&w).life.echoed.iter().cloned());
            // Half the lives never leave the block. Of the others, whoever plays to win goes when
            // it is hot or somebody is hurt, and the rest go every time.
            // TIME=stay, sense or leave makes everybody do the same, to weigh the two buttons.
            let pl = p(&w);
            let worn = pl.heat > 45 || pl.life.health < 45 || pl.crew.iter().any(|m| m.hurt);
            let careful = seed % STYLES == 2;
            let leave = match time {
                "stay" => false,
                "leave" => true,
                "sense" => worn,
                _ => !(seed / STYLES).is_multiple_of(2) && (worn || !careful),
            };
            t.trips += u32::from(leave && pl.can_leave());
            if leave || pl.in_prison() {
                assert!(w.fast_forward(ID, 4).unwrap() > 0, "seed {seed} stuck");
            } else {
                w.end_week(ID).unwrap();
            }
            let now = p(&w).empire.holds.len();
            t.won += now.saturating_sub(cities) as u32;
            t.fell += cities.saturating_sub(now) as u32;
            for e in p(&w).ledger.iter().rev().take_while(|e| e.tick >= was) {
                if e.tick == was && e.text.en.contains("for Sol Brenner") {
                    let paid = e.text.en[1..].split(' ').next().unwrap_or("0");
                    *t.law.entry("lawyers").or_default() += 1;
                    *t.law.entry("cash").or_default() += paid.parse::<i64>().unwrap_or(0);
                }
                if e.tick == was {
                    continue;
                }
                for why in [
                    "changes the locks",
                    "rises. By",
                    "is gone. They",
                    "holds. They leave",
                ] {
                    if e.text.en.contains(why) {
                        *t.causes.entry(why).or_default() += 1;
                    }
                }
            }
            t.most = t.most.max(now);
            if now > 0 {
                t.first.get_or_insert(year);
            }
            if p(&w).has_flag(crate::COAST_TO_COAST) {
                t.coast.get_or_insert(year);
            }
            let after = mine(&w);
            t.lost += before.iter().filter(|c| !after.contains(c)).count();
        }
        let pl = p(&w);
        t.weeks = w.tick / TICKS_PER_WEEK;
        t.years = date_at(w.tick).year;
        t.generation = pl.life.generation;
        t.ending = pl.life.ending.clone().unwrap();
        t.echoed.extend(pl.life.echoed.iter().cloned());
        t.afterword = pl.life.afterword.len();
        t.goals = (pl.flags.iter())
            .filter(|f| f.starts_with("whole:") || *f == "crew_whole")
            .count();
        assert!(ending(&t.ending).is_some(), "unknown ending {}", t.ending);
        // However it is played, the story never goes silent.
        assert!(
            t.quiet.0 <= 60,
            "seed {seed}, {mode:?}: quiet for {:?}",
            t.quiet
        );
        t
    }

    #[test]
    fn easy_and_hard_lives_play_through_too() {
        std::thread::scope(|sc| {
            for mode in [crate::Difficulty::Easy, crate::Difficulty::Hard] {
                for seed in 0..8 {
                    sc.spawn(move || careless_life(seed, mode));
                }
            }
        });
    }

    #[test]
    fn years_move_a_life_on_without_any_turf() {
        let mut w = world();
        let t = w.tick;
        pm(&mut w).start_life(t);
        for (stage, year) in [
            (Stage::CornerKid, 1984),
            (Stage::Crew, 1987),
            (Stage::Boss, 1994),
        ] {
            let pl = pm(&mut w);
            pl.life.stage = stage;
            pl.life.promotion = None;
            pl.life.declined = None;
            pl.respect = 0;
            pl.life.year = year - 1;
            pl.stage_check(t);
            assert_eq!(pl.life.promotion, None, "{stage:?}");
            pl.life.year = year;
            pl.stage_check(t);
            assert_eq!(pl.life.promotion, next_stage(stage));
            assert!(pl.offer_line().en.contains("don't hold"));
        }
    }

    /// Whole lives over the real data: no panic, no dead-end card, always an ending.
    /// `cargo test -p engine whole_lives -- --nocapture` prints the tallies.
    #[test]
    fn whole_lives_play_through_to_an_ending() {
        // LIVES=200 plays more of them, for balancing; MODE=hard on another difficulty.
        let mode = std::env::var("MODE")
            .ok()
            .and_then(|m| crate::Difficulty::parse(&m))
            .unwrap_or_default();
        let seeds: u64 = std::env::var("LIVES")
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or(24);
        let lives: Vec<Tally> = std::thread::scope(|sc| {
            let runs: Vec<_> = (0..seeds)
                .map(|s| sc.spawn(move || careless_life(s, mode)))
                .collect();
            runs.into_iter().map(|r| r.join().unwrap()).collect()
        });
        let mut all = std::collections::BTreeSet::new();
        for (seed, t) in lives.iter().enumerate() {
            println!(
                "life {seed:>2}: {} cards ({} different), {} turns, {} weeks, ended {} as {} (gen {}, {:?}), unaffordable {:?}",
                t.cards,
                t.seen.len(),
                t.turns,
                t.weeks,
                t.years,
                t.ending,
                t.generation,
                t.stage,
                t.broke
            );
            all.extend(t.seen.iter().cloned());
        }
        let never: Vec<&str> = life_events()
            .iter()
            .map(|s| s.id.as_str())
            .filter(|id| !all.contains(*id))
            .collect();
        let mut times = std::collections::BTreeMap::<&str, u32>::new();
        let mut ends = std::collections::BTreeMap::<&str, u32>::new();
        for t in &lives {
            for (id, n) in &t.times {
                *times.entry(id).or_default() += n;
            }
            *ends.entry(&t.ending).or_default() += 1;
        }
        let mut often: Vec<_> = times.into_iter().collect();
        often.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        println!(
            "most frequent, all lives: {:?}",
            &often[..12.min(often.len())]
        );
        println!("endings: {ends:?}");
        let mut back: Vec<_> = lives.iter().map(|t| t.echoed.len()).collect();
        back.sort_unstable();
        println!(
            "echoes in a life: median {}, most {}; {} of {} ever seen; closing lines {:.1} a life",
            back[back.len() / 2],
            back[back.len() - 1],
            lives
                .iter()
                .flat_map(|t| &t.echoed)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            crate::echoes().len(),
            lives.iter().map(|t| t.afterword).sum::<usize>() as f64 / lives.len() as f64
        );
        let heirs = lives.iter().filter(|t| t.generation > 1).count();
        println!("lives with an heir: {heirs} of {}", lives.len());
        for style in 0..STYLES as usize {
            let mid = |mut v: Vec<i64>| {
                v.sort_unstable();
                v.get(v.len() / 2).copied().unwrap_or_default()
            };
            let mine = || lives.iter().skip(style).step_by(STYLES as usize);
            print!("money, play style {style}:");
            for y in 1981..=1992 {
                let at: Vec<_> = mine().filter_map(|t| t.purse.get(&y)).collect();
                print!(
                    " {y} ${} +{}/wk {}c;",
                    mid(at.iter().map(|x| x.0).collect()),
                    mid(at.iter().map(|x| x.1).collect()),
                    mid(at.iter().map(|x| x.2 as i64).collect())
                );
            }
            println!(
                " corners lost {}, most cash {}, longest quiet {:?}",
                mid(mine().map(|t| t.lost as i64).collect()),
                mid(mine().map(|t| t.peak).collect()),
                mine().map(|t| t.quiet).max()
            );
            let bought = (1..=13).map(|step| {
                let weeks: Vec<i64> = (mine().filter_map(|t| t.room.get(&step)))
                    .map(|w| *w as i64)
                    .collect();
                format!("{step}: {} lives, week {}", weeks.len(), mid(weeks.clone()))
            });
            println!("back room, {}", bought.collect::<Vec<_>>().join("; "));
        }
        for style in 0..STYLES as usize {
            let mine = || lives.iter().skip(style).step_by(STYLES as usize);
            let mid = |mut v: Vec<i64>| {
                v.sort_unstable();
                v.get(v.len() / 2).copied().unwrap_or_default()
            };
            let mut ends = std::collections::BTreeMap::<String, u32>::new();
            for (f, _) in mine().flat_map(|t| &t.feuds) {
                *ends.entry(format!("{f:?}")).or_default() += 1;
            }
            println!(
                "lives with a rival, play style {style}: beats {} (most {}), corners they took {} (most {}), a feud lasts {} years, longest wait {} weeks, ended {ends:?}, goals closed {:.1}",
                mid(mine().map(|t| t.foe_beats as i64).collect()),
                mine().map(|t| t.foe_beats).max().unwrap_or_default(),
                mid(mine().map(|t| t.foe_took as i64).collect()),
                mine().map(|t| t.foe_took).max().unwrap_or_default(),
                mid(mine().flat_map(|t| &t.feuds).map(|f| f.1 as i64).collect()),
                mine().map(|t| t.foe_wait).max().unwrap_or_default(),
                mine().map(|t| t.goals).sum::<usize>() as f64 / mine().count().max(1) as f64
            );
        }
        for style in 0..STYLES as usize {
            let mine = || lives.iter().skip(style).step_by(STYLES as usize);
            let at = |l: usize| {
                let mut v: Vec<u64> = mine().filter_map(|t| t.levels.get(l).copied()).collect();
                v.sort_unstable();
                v.get(v.len() / 2)
                    .map_or("never".into(), |w| format!("{w} ({})", v.len()))
            };
            println!(
                "week of each level, play style {style}: {:?}",
                (0..11).map(at).collect::<Vec<String>>()
            );
        }
        for style in [1, 2] {
            let mine = || lives.iter().skip(style).step_by(STYLES as usize);
            let mid = |mut v: Vec<i64>| {
                v.sort_unstable();
                v.get(v.len() / 2).copied().unwrap_or_default()
            };
            print!("empire, play style {style}:");
            for y in [1986, 1988, 1990, 1993, 1996, 2000, 2004] {
                let at: Vec<_> = mine().filter_map(|t| t.empire_take.get(&y)).collect();
                print!(
                    " {y} {}v +{}/wk;",
                    mid(at.iter().map(|x| x.1 as i64).collect()),
                    mid(at.iter().map(|x| x.0).collect())
                );
            }
            let mut why = BTreeMap::<&str, u32>::new();
            for (k, n) in mine().flat_map(|t| &t.causes) {
                *why.entry(k).or_default() += n;
            }
            println!(
                " {why:?}, trips {} of {} turns, wars {}, won {}, lost {}, most at once {} (best {}), first {}, coast {} of {} in {:?}",
                mid(mine().map(|t| t.trips as i64).collect()),
                mid(mine().map(|t| t.turns as i64).collect()),
                mid(mine().map(|t| t.wars as i64).collect()),
                mid(mine().map(|t| t.won as i64).collect()),
                mid(mine().map(|t| t.fell as i64).collect()),
                mid(mine().map(|t| t.most as i64).collect()),
                mine().map(|t| t.most).max().unwrap_or_default(),
                mid(mine().filter_map(|t| t.first).map(i64::from).collect()),
                mine().filter(|t| t.coast.is_some()).count(),
                mine().count(),
                mine().filter_map(|t| t.coast).collect::<Vec<_>>()
            );
        }
        for style in 0..STYLES as usize {
            let mut heat: Vec<u8> = (lives.iter().skip(style).step_by(STYLES as usize))
                .flat_map(|t| t.heat.iter().copied())
                .collect();
            heat.sort_unstable();
            let at = |pc: usize| heat[(heat.len() - 1) * pc / 100];
            let lived = lives.iter().skip(style).step_by(STYLES as usize);
            let mut law = BTreeMap::<&str, i64>::new();
            for (k, n) in lived.clone().flat_map(|t| &t.law) {
                *law.entry(k).or_default() += n;
            }
            println!(
                "the law, play style {style}, {} lives: {law:?}",
                lived.count()
            );
            println!(
                "heat, play style {style}: median {}, 90% {}, 99% {}",
                at(50),
                at(90),
                at(99)
            );
        }
        println!(
            "{} of {} life storylets seen; never: {never:?}",
            life_events().len() - never.len(),
            life_events().len()
        );
    }

    #[test]
    fn childhood_opens_with_dutch_and_fits_its_cards_in_ten_weeks() {
        let real = life_events().iter().any(|s| s.id == "s16_morning");
        assert!(real, "the early life is written");
        for seed in 0..12u64 {
            let mut w = crate::starting_world(seed).unwrap();
            let city = w.cities[0].id.clone();
            w.join(ID, "Rosa Vance", "", &city).unwrap();
            for id in crate::FIRST_NIGHT {
                assert!(p(&w).in_first_night());
                w.choose(ID, id, 0).unwrap();
            }
            let mut seen = Vec::new();
            while p(&w).life.stage == Stage::Childhood {
                w.end_week(ID).unwrap();
                while let Some(id) = p(&w).situation.clone() {
                    // A follow-up reached by `next` is not the First Night.
                    assert!(!p(&w).in_first_night(), "{id}");
                    let open = p(&w).open_choices(situation(&id).unwrap());
                    let cash = p(&w).cash;
                    pm(&mut w).cash = 1_000;
                    w.choose(ID, &id, open.iter().position(|o| *o).unwrap())
                        .unwrap();
                    pm(&mut w).cash = cash;
                    seen.push(id);
                }
            }
            assert_eq!(seen[0], "s16_morning", "seed {seed}");
            for beat in ["brody", "pg_tin", "s16_sneakers", "s16_window", "s16_bell"] {
                assert!(seen.iter().any(|s| s == beat), "seed {seed}: no {beat}");
            }
            assert!(
                seen.iter().filter(|s| s.starts_with("s16_")).count() >= 6,
                "seed {seed}: {seen:?}"
            );
        }
    }

    #[test]
    fn a_blow_hurts_less_on_easy_and_the_first_fatal_one_is_a_hospital_stay() {
        let left = |mode, blows: usize| {
            let mut w = world();
            jump_to(&mut w, 1983);
            let t = w.tick;
            let pl = pm(&mut w);
            pl.start_life(t);
            pl.difficulty = mode;
            pl.life.health = 50;
            for _ in 0..blows {
                pl.apply(t, &[PEffect::Health(-40)]);
            }
            (pl.life.health, pl.life.fallen.is_some())
        };
        use crate::Difficulty::{Easy, Hard, Medium};
        assert_eq!(left(Medium, 1), (10, false));
        assert_eq!(left(Easy, 1), (26, false));
        assert_eq!(left(Hard, 1), (0, true));
        assert_eq!(left(Medium, 2), (0, true));
        assert_eq!(left(Easy, 3), (15, false));
        assert_eq!(left(Easy, 4), (0, true));
    }

    #[test]
    fn retiring_in_old_age_ends_the_story() {
        let mut w = world();
        assert_eq!(w.retire(ID).unwrap_err(), GameError::NotLastChapter);
        jump_to(&mut w, 2006);
        let t = w.tick;
        pm(&mut w).start_life(t);
        pm(&mut w).life.stage = Stage::LastChapter;
        pm(&mut w).life.children.push(Child {
            name: "Sam".into(),
            born: 0,
        });
        w.retire(ID).unwrap();
        let pl = p(&w);
        assert_eq!(pl.life.ending.as_deref(), Some(FALLBACK_ENDING));
        let s = pl.life.succession.as_ref().expect("the heir is named");
        assert!(!s.took_over);
        assert_eq!(s.heir, "Sam");
        assert_eq!(pl.life.lineage.last().unwrap().end, Fall::Retired);
    }

    #[test]
    fn fast_forward_stops_when_the_player_is_needed() {
        let mut w = world();
        jump_to(&mut w, 1982);
        let t = w.tick;
        pm(&mut w).start_life(t);
        pm(&mut w).life.stage = Stage::CornerKid;
        let skipped = w.fast_forward(ID, 200).unwrap();
        assert!((1..=53).contains(&skipped), "skipped {skipped}");
        let pl = p(&w);
        assert!(
            pl.situation.is_some()
                || pl.threat.is_some()
                || pl.life.year == 1983
                || pl.life.promotion.is_some()
                || pl.heat >= 50
                || pl.life.health < 40
                || skipped == 200
        );
        assert_eq!(pl.life.skip.as_ref().unwrap().turns, skipped);
        // Something already waiting: nothing is skipped.
        pm(&mut w).situation = crate::player::situations()
            .iter()
            .find(|s| s.weight > 0)
            .map(|s| s.id.clone());
        assert_eq!(w.fast_forward(ID, 10).unwrap(), 0);
        // In the last chapter one turn is one year.
        let mut w = world();
        jump_to(&mut w, 2010);
        let t = w.tick;
        pm(&mut w).start_life(t);
        pm(&mut w).life.stage = Stage::LastChapter;
        pm(&mut w).life.age = 50;
        let year = date_at(w.tick).year;
        let n = w.fast_forward(ID, 3).unwrap();
        assert!((1..=3).contains(&n));
        if !p(&w).campaign_over() {
            assert_eq!(date_at(w.tick).year, year + n as i32);
        }
    }

    /// A grown boss with four corners and a crew, on a week with nothing planned.
    fn boss() -> World {
        let mut w = world();
        jump_to(&mut w, 1986);
        let t = w.tick;
        let pl = pm(&mut w);
        pl.start_life(t);
        pl.life.stage = Stage::Crew;
        pl.life.story_next = t + 100 * TICKS_PER_WEEK;
        pl.last_situation = t;
        pl.respect = 80;
        pl.hustle = pl.hustle_max();
        pl.ensure_hood();
        for s in &mut pl.hood {
            if ["stoop", "kim", "shelter", "rialto"].contains(&s.id.as_str()) {
                s.holder = Holder::You;
            }
        }
        pl.corners = 4;
        pl.crew = ["Ox", "Bea"]
            .map(|n| CrewMember::new(n, crate::Trait::Loyal, 70))
            .to_vec();
        w
    }

    #[test]
    fn energy_left_over_is_carried_into_the_next_week_up_to_two() {
        for (left, next) in [(0, 6), (1, 7), (2, 8), (6, 8)] {
            let mut w = boss();
            pm(&mut w).hustle = left;
            assert_eq!(p(&w).kept_energy(), left.min(CARRY_MAX));
            w.end_week(ID).unwrap();
            assert_eq!((p(&w).hustle, p(&w).hustle_max()), (next, 6));
        }
        // Eight never becomes ten, and a good turn does not cut it back to six.
        let mut w = boss();
        pm(&mut w).hustle = 8;
        let t = w.tick;
        pm(&mut w).apply(t, &[PEffect::Hustle(1)]);
        assert_eq!(p(&w).hustle, 8);
        pm(&mut w).apply(t, &[PEffect::Hustle(-1)]);
        assert_eq!(p(&w).hustle, 7);
        w.end_week(ID).unwrap();
        assert_eq!(p(&w).hustle, 8);
    }

    #[test]
    fn leaving_town_cools_and_heals_but_the_till_runs_light() {
        let mut stay = boss();
        for pl in &mut stay.players {
            pl.heat = 60;
            pl.life.health = 40;
            pl.crew[0].hurt = true;
        }
        let mut away = stay.clone();
        stay.end_week(ID).unwrap();
        assert_eq!(away.fast_forward(ID, 1).unwrap(), 1);
        let (s, a) = (p(&stay), p(&away));
        let skip = a.life.skip.clone().unwrap();
        assert!(a.heat + 10 <= s.heat, "{} against {}", a.heat, s.heat);
        assert_eq!(a.life.health, s.life.health + AWAY_HEAL);
        assert!(a.crew[0].weak < s.crew[0].weak);
        assert!(!a.crew[0].hurt && !s.crew[0].hurt);
        assert_eq!((a.hustle, s.hustle), (6, 8));
        assert_eq!(a.respect, s.respect - AWAY_RESPECT);
        let (full, light) = (s.weeks.last().unwrap(), a.weeks.last().unwrap());
        assert_eq!(light.take, full.take * AWAY_TAKE / 100);
        assert_eq!(s.cash - a.cash, skip.lost + (s.walks_off() - a.walks_off()));
        assert!(skip.gone && skip.lost > 0 && skip.heat < 0 && skip.health > 0);
        assert_eq!(a.gone, None, "home again");
    }

    #[test]
    fn a_quiet_trip_lasts_and_small_business_goes_to_the_ledger() {
        let mut weeks = Vec::new();
        let mut turned_away = 0;
        for seed in 0..20 {
            let mut w = boss();
            w.seed = seed;
            let most = p(&w).longest_skip();
            let turns = w.fast_forward(ID, most).unwrap();
            let pl = p(&w);
            let skip = pl.life.skip.as_ref().unwrap();
            assert_eq!(skip.weeks.len() as u32, turns);
            assert_eq!(skip.weeks.last().unwrap().cash, skip.cash);
            turned_away += (pl.ledger.iter())
                .filter(|e| e.text.en.starts_with("Somebody came by"))
                .count();
            // Whoever could not get through still can, once the player is home.
            assert!(!pl.has_flag("seen:reporter"));
            weeks.push(turns);
        }
        weeks.sort_unstable();
        assert!(weeks[10] >= 4, "{weeks:?}");
        assert!(turned_away > 0);
    }

    #[test]
    fn no_trip_at_first_from_a_cell_in_old_age_or_with_somebody_at_the_door() {
        // At sixteen somebody needs them every day of the first weeks.
        assert!(!p(&world()).can_leave());
        // Inside, time still passes, a few weeks at a time, under the old rules.
        let mut w = boss();
        let t = w.tick;
        pm(&mut w).apply(t, &[PEffect::Prison(6)]);
        assert!(!p(&w).can_leave());
        assert_eq!(p(&w).kept_energy(), 0);
        let (respect, most) = (p(&w).respect, p(&w).longest_skip());
        assert!(w.fast_forward(ID, most).unwrap() > 0);
        let skip = p(&w).life.skip.clone().unwrap();
        assert!(!skip.gone && skip.lost == 0);
        assert!(p(&w).respect >= respect);
        let mut w = boss();
        pm(&mut w).apply(t, &[PEffect::Prison(3)]);
        w.end_week(ID).unwrap();
        assert_eq!(p(&w).hustle, p(&w).hustle_max(), "nothing to carry");

        // In the last chapter a turn is a year, and one button is enough.
        let mut w = boss();
        jump_to(&mut w, 2010);
        pm(&mut w).life.stage = Stage::LastChapter;
        assert!(!p(&w).can_leave());
        assert_eq!(p(&w).kept_energy(), 0);

        // A raid at the door is answered before anything else.
        let mut w = boss();
        pm(&mut w).situation = Some(crate::RAID_DOOR.into());
        let before = w.tick;
        assert_eq!(w.fast_forward(ID, 8).unwrap_err(), GameError::AnswerFirst);
        assert_eq!(w.end_week(ID).unwrap_err(), GameError::AnswerFirst);
        assert_eq!(w.tick, before);
        // One announced while away brings the player home.
        let mut w = boss();
        pm(&mut w).threat = Some(crate::player::Threat {
            kind: crate::player::ThreatKind::Rivals,
            due: before + TICKS_PER_WEEK,
        });
        pm(&mut w).respect = 0;
        assert_eq!(w.fast_forward(ID, 8).unwrap(), 1);
        assert_eq!(p(&w).situation.as_deref(), Some(crate::player::RIVALS_DOOR));
    }

    #[test]
    fn a_save_from_before_the_two_choices_opens() {
        let old: Skip = ron::from_str("(turns: 3, cash: 40, heat: -9, respect: 0)").unwrap();
        assert_eq!((old.turns, old.gone, old.weeks.len()), (3, false, 0));
        let mut w = boss();
        w.fast_forward(ID, 1).unwrap();
        let saved = ron::to_string(p(&w)).unwrap();
        assert!(!saved.contains("gone:Some"), "being away is never saved");
        assert_eq!(&ron::from_str::<Player>(&saved).unwrap(), p(&w));
    }

    #[test]
    fn a_long_birthday_run_never_panics_on_the_calendar() {
        let d = date_at(WEEKS_PER_YEAR * TICKS_PER_WEEK * 80);
        assert!(d.year >= 2059);
        assert_eq!(
            crate::calendar::era_at(WEEKS_PER_YEAR * TICKS_PER_WEEK * 80),
            crate::Era::Millennium
        );
    }
}
