use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::hood::{Holder, Spot};
use crate::identity::{Background, Identity, Temperament, gendered};
use crate::jobs::Job;
use crate::powers::{COOL, LOYALTY};
use crate::progress::{Event, Perk, Snapshot};
use crate::rng::Rng;
use crate::week::{WeekMark, WeekReport};
use crate::world::Text;

pub const HUSTLE_MAX: u8 = 6;
/// Most energy a week can hand on to the next, on top of the usual maximum.
pub const CARRY_MAX: u8 = 2;
const LEDGER_KEEP: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trait {
    Careful,
    Driver,
    Muscle,
    Hothead,
    Smart,
    Loyal,
    Greedy,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrewMember {
    pub name: String,
    pub trait_: Trait,
    pub loyalty: u8,
    /// Hurt in a fight: no use in a Force attempt until a doctor sees them or the week ends.
    #[serde(default)]
    pub hurt: bool,
    /// A portrait id; empty for the people of the story and in older saves.
    #[serde(default)]
    pub face: String,
    /// Weeks a hit went well with them there: what their level comes from (see `crew`).
    #[serde(default)]
    pub wins: u8,
    /// Weeks left in a cell.
    #[serde(default)]
    pub away: u8,
    /// Weeks they stay weak after a bad week.
    #[serde(default)]
    pub weak: u8,
    /// Out on a hit this week: not free to fight for a city too.
    #[serde(default)]
    pub busy: bool,
    /// At the wheel of a load, until it lands (see `runs`).
    #[serde(default)]
    pub road: bool,
    /// Hits in a row that went without them.
    #[serde(default)]
    pub home: u8,
    /// The last thing they did, with the year.
    #[serde(default)]
    pub last: Option<Text>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    Good,
    Bad,
    #[default]
    Plain,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub tick: u64,
    pub text: Text,
    pub tone: Tone,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PEffect {
    Cash(i64),
    Heat(i16),
    Respect(i32),
    Standing(i32),
    Corners(i32),
    Hustle(i8),
    /// Deacon, Lulu or Tommy from the First Night, or any other name as a loyal newcomer.
    Recruit(String),
    Lose(String),
    /// A Black Book page the player doesn't have yet.
    Page,
    /// The fight over a contested corner is over: the gang stops pushing.
    Settle,
    /// The gang unit kicks in the door: a seizure and a lost corner, unless the heat has cooled.
    Raid,
    /// Rival soldiers move on your weakest corner: it falls if you are outnumbered.
    RivalMove,
    /// Hand your weakest corner to the rivals.
    Cede,
    /// A share of the cash on hand, in percent: negative to lose it.
    CashShare(i64),
    // ── The life campaign (docs/life-campaign.md) ──
    /// 0 to 100; at 0 the player dies.
    Health(i16),
    /// 0 to 100; low Nerve locks panic choices, 0 brings a breakdown.
    Nerve(i16),
    /// 0 to 100: how the neighbourhood sees you.
    Heart(i16),
    /// Moves a multi-year arc's counter by this much (arc id, steps).
    Arc(String, i8),
    /// Changes one person's Bond, -100 to 100 (cast id, amount).
    Bond(String, i16),
    /// The player gains a trait: Hothead, Careful, Charmer, Bookish, Loyal, Greedy, Pious or Cold.
    Trait(String),
    /// A sentence of this many weeks.
    Prison(u16),
    /// The life ends here; the text id names the cause.
    Death(String),
    /// A child is born to the player.
    Child,
    /// Offers the next life stage.
    Promote,
    /// The campaign ends with this ending id from data/endings.ron.
    End(String),
    /// That many of the oldest cards come off the Law's wall (see law.rs).
    Law(u8),
    /// An answer to the rival's card (see nemesis.rs).
    Foe(crate::nemesis::FoeEffect),
}

/// Where a life stands; see docs/life-campaign.md §3.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Stage {
    #[default]
    Childhood,
    CornerKid,
    Crew,
    Boss,
    Kingpin,
    LastChapter,
}

/// A number a storylet can be gated on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    Cash,
    Respect,
    Heat,
    Health,
    Nerve,
    Heart,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Later {
    pub in_ticks: u64,
    pub effects: Vec<PEffect>,
    pub note: Text,
    pub tone: Tone,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub label: Text,
    pub hint: Text,
    pub result: Text,
    #[serde(default)]
    pub effects: Vec<PEffect>,
    #[serde(default)]
    pub later: Vec<Later>,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub next: Option<String>,
    /// Portraits shown on the choice, from the cast.
    #[serde(default)]
    pub faces: Vec<String>,
    /// Played by hand: `result`, `effects` and `flags` are for a win, `lost` for the rest.
    #[serde(default)]
    pub play: Option<crate::opening::Scene>,
    #[serde(default)]
    pub lost: Option<crate::opening::Lost>,
    /// Cash the choice needs on hand; it cannot be picked without it.
    #[serde(default)]
    pub cost: i64,
    /// Flags the player must have for this choice to show.
    #[serde(default)]
    pub requires: Vec<String>,
    /// Flags that hide this choice.
    #[serde(default)]
    pub lacks: Vec<String>,
    /// A trait the player must have for this choice to show.
    #[serde(default)]
    pub needs_trait: Option<String>,
}

/// A dilemma. Text may use {city}, {power} and {boss}, filled in from the player's city.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Situation {
    pub id: String,
    /// Who brings it to you, from the cast.
    #[serde(default)]
    pub speaker: Option<String>,
    pub title: Text,
    pub body: Text,
    pub choices: Vec<Choice>,
    /// 0 = only reached through `next` (the First Night); otherwise how often it comes up.
    #[serde(default)]
    pub weight: u32,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub min_corners: u32,
    /// A named corner the player must hold for this to come up.
    #[serde(default)]
    pub holds: Option<String>,
    #[serde(default)]
    pub repeatable: bool,
    // ── Life campaign gates; all optional ──
    #[serde(default)]
    pub min_age: Option<u8>,
    #[serde(default)]
    pub max_age: Option<u8>,
    /// The stages it can come up in; empty means any.
    #[serde(default)]
    pub stages: Vec<Stage>,
    #[serde(default)]
    pub min_year: Option<u16>,
    #[serde(default)]
    pub max_year: Option<u16>,
    /// Months (1 to 12) it can come up in; empty means any.
    #[serde(default)]
    pub months: Vec<u8>,
    /// Flags that keep it away.
    #[serde(default)]
    pub lacks: Vec<String>,
    /// Each stat must be at least this.
    #[serde(default)]
    pub at_least: Vec<(Stat, i64)>,
    /// Each stat must be at most this.
    #[serde(default)]
    pub at_most: Vec<(Stat, i64)>,
    /// An arc beat: comes up only when that arc's counter equals the step.
    #[serde(default)]
    pub arc: Option<(String, u8)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Due {
    pub due: u64,
    pub effects: Vec<PEffect>,
    pub note: Text,
    pub tone: Tone,
    /// What a crew member hides: nothing comes of it if they have already left.
    #[serde(default)]
    pub who: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub nickname: String,
    pub city: String,
    pub cash: i64,
    pub heat: u8,
    pub respect: i32,
    pub standing: i32,
    pub hustle: u8,
    pub corners: u32,
    pub crew: Vec<CrewMember>,
    pub flags: Vec<String>,
    pub ledger: Vec<Entry>,
    pub scheduled: Vec<Due>,
    pub situation: Option<String>,
    pub joined: u64,
    pub last_situation: u64,
    pub actions: u64,
    #[serde(default)]
    pub rep: u32,
    #[serde(default)]
    pub jobs: Vec<Job>,
    #[serde(default)]
    pub jobs_done: u32,
    #[serde(default)]
    pub streak: u32,
    #[serde(default)]
    pub best_streak: u32,
    #[serde(default)]
    pub shift_day: u32,
    /// Banked nights: ending the day spends one. See `night.rs`.
    #[serde(default = "crate::night::first_bank")]
    pub nights: u8,
    #[serde(default)]
    pub pages: Vec<u8>,
    #[serde(default)]
    pub page_misses: u32,
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub event_seq: u64,
    #[serde(default)]
    pub noted: u64,
    #[serde(default)]
    pub seen: Option<Snapshot>,
    #[serde(default)]
    pub rolls: u64,
    /// The world's seed, so two lives on one account do not share their luck.
    #[serde(default)]
    pub luck_seed: u64,
    #[serde(default)]
    pub identity: Identity,
    /// Every corner of the neighbourhood, as this player's game stands.
    #[serde(default)]
    pub hood: Vec<Spot>,
    /// The corner a gang wants back, if any.
    #[serde(default)]
    pub contested: Option<String>,
    /// Weeks before the crew has the last corner in hand and can go after another.
    #[serde(default)]
    pub settling: u8,
    #[serde(default)]
    pub week_mark: Option<WeekMark>,
    /// The last few weeks, as the paper printed them.
    #[serde(default)]
    pub weeks: Vec<WeekReport>,
    #[serde(default)]
    pub threat: Option<Threat>,
    /// Losses taken since the player last looked; at most one per absence.
    #[serde(default)]
    pub losses: u8,
    /// Chosen at the start, kept by every heir.
    #[serde(default)]
    pub difficulty: crate::Difficulty,
    /// The life campaign: age, stage, body, family, heirs and ending. See campaign.rs.
    #[serde(default)]
    pub life: crate::campaign::Life,
    /// The boss who is after them. See nemesis.rs.
    #[serde(default)]
    pub nemesis: Option<crate::nemesis::Nemesis>,
    /// The cities won, the war being fought, and the pacts.
    #[serde(default)]
    pub empire: crate::empire::Empire,
    /// What the police can prove, and who is inside for it. See law.rs.
    #[serde(default)]
    pub law: crate::law::CaseFile,
    /// The load on the road, the rumours and the last sale. See runs.rs.
    #[serde(default)]
    pub runs: crate::runs::Runs,
    /// The name and colour of the player's gang, once it has them.
    #[serde(default)]
    pub gang: Option<crate::opening::Gang>,
    /// What stands in the gang's back room, in the order it came. See backroom.rs.
    #[serde(default)]
    pub room: Vec<String>,
    /// The powers picked at each level, and the street name they earned. See powers.rs.
    #[serde(default)]
    pub path: crate::powers::Path,
    /// Out of town: only while the weeks of `World::fast_forward` play, never saved.
    #[serde(skip)]
    pub(crate) gone: Option<crate::campaign::Gone>,
}

/// A threat is announced a full week ahead, so there is always a turn to answer it in.
const THREAT_NOTICE: u64 = crate::calendar::TICKS_PER_WEEK;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreatKind {
    Raid,
    Rivals,
}

/// The scenes a due threat turns into: the player answers them, nothing lands while they are away.
pub const RAID_DOOR: &str = "raid_door";
pub const RIVALS_DOOR: &str = "rivals_door";
pub use crate::opening::FIRST_NIGHT;

/// A loss announced ahead. On `due`, if the danger still stands, it waits as a scene to answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Threat {
    pub kind: ThreatKind,
    pub due: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    Dice,
    Collect,
    Recruit,
    TakeCorner,
    LayLow,
}

impl Act {
    pub const ALL: [Act; 5] = [
        Act::Dice,
        Act::Collect,
        Act::Recruit,
        Act::TakeCorner,
        Act::LayLow,
    ];

    pub fn cost(self) -> u8 {
        match self {
            Act::Recruit | Act::TakeCorner => 2,
            _ => 1,
        }
    }

    pub fn parse(s: &str) -> Option<Act> {
        Act::ALL.into_iter().find(|a| format!("{a:?}") == s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rung {
    Corner,
    Block,
    District,
    City,
}

#[derive(Debug, PartialEq, Eq)]
pub enum GameError {
    UnknownPlayer,
    UnknownCity,
    BadName,
    NotYourSituation,
    NoSuchChoice,
    FirstNightFirst,
    NoHustle,
    AlreadyClaimed,
    WorldFull,
    NoSuchCorner,
    CannotTake,
    CannotAfford,
    CannotSpend,
    NoNight,
    /// The choice's gates (flags, trait, Nerve) keep it closed.
    ChoiceClosed,
    /// Inside: only the week can end, and storylets can be answered.
    InPrison,
    /// Health under 25: only resting is possible.
    TooHurt,
    /// The campaign has ended; only the ending screen is left.
    CampaignOver,
    /// No promotion is on offer.
    NoPromotion,
    /// Years pass one per turn only in the last chapter.
    NotLastChapter,
    /// A raid or the rivals are at the door: answer that scene first.
    AnswerFirst,
    /// The game that was played is not the one on the table any more (another tab, another week).
    StaleGame,
}

/// Player ids come from the browser: 8 to 64 letters, digits or dashes.
pub fn valid_id(id: &str) -> bool {
    (8..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for GameError {}

pub(crate) fn tx(en: impl Into<String>, fr: impl Into<String>) -> Text {
    Text {
        en: en.into(),
        fr: fr.into(),
    }
}

pub fn situations() -> &'static [Situation] {
    static CATALOG: OnceLock<Vec<Situation>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut all: Vec<Situation> = ron::from_str(include_str!("../../../data/opening.ron"))
            .expect("data/opening.ron is valid");
        let rest: Vec<Situation> = ron::from_str(include_str!("../../../data/situations.ron"))
            .expect("data/situations.ron is valid");
        all.extend(rest);
        crate::legacy::add_to(&mut all);
        all
    })
}

/// A storylet by id, from the old catalog or the life storylets.
pub fn situation(id: &str) -> Option<&'static Situation> {
    situations()
        .iter()
        .chain(crate::life::life_events())
        .chain(crate::nemesis::foe_cards())
        .find(|s| s.id == id)
}

fn first_night_member(name: &str) -> Option<CrewMember> {
    let (name, trait_) = match name {
        "Deacon" => ("Deacon", Trait::Smart),
        "Lulu" => ("Lulu Reyes", Trait::Driver),
        "Tommy" => ("Tommy Vance", Trait::Muscle),
        _ => return None,
    };
    Some(CrewMember::new(name, trait_, 70))
}

const FIRST: [&str; 16] = [
    "Ray", "Nico", "Dee", "Marcus", "Benny", "Toni", "Sal", "Rico", "Jojo", "Vera", "Earl",
    "Manny", "Tasha", "Lenny", "Kiki", "Wes",
];
pub(crate) const LAST: [&str; 16] = [
    "Coles", "Duarte", "Pike", "Okafor", "Brandt", "Russo", "Kim", "Harlan", "Vega", "Moss",
    "Quinn", "Abara", "Lyle", "Novak", "Price", "Santos",
];
const TRAITS: [Trait; 7] = [
    Trait::Careful,
    Trait::Driver,
    Trait::Muscle,
    Trait::Hothead,
    Trait::Smart,
    Trait::Loyal,
    Trait::Greedy,
];

impl Player {
    pub fn new(id: String, name: String, nickname: String, city: String, tick: u64) -> Player {
        Player {
            id,
            name,
            nickname,
            city,
            cash: 10,
            heat: 5,
            respect: 0,
            standing: 0,
            hustle: 3,
            corners: 0,
            crew: Vec::new(),
            flags: Vec::new(),
            ledger: Vec::new(),
            scheduled: Vec::new(),
            situation: Some(FIRST_NIGHT[0].into()),
            joined: tick,
            last_situation: tick,
            nights: crate::night::first_bank(),
            ..Player::default()
        }
    }

    /// A text with its gendered markers resolved for this player.
    pub fn says(&self, text: &Text) -> Text {
        let g = self.identity.gender;
        Text {
            en: gendered(&text.en, g),
            fr: gendered(&text.fr, g),
        }
    }

    /// Sets who the player is and applies their background's head start.
    pub(crate) fn set_identity(&mut self, identity: Identity) {
        match identity.background {
            Background::Block => self.standing += 6,
            Background::Juvie => {
                self.respect += 6;
                self.heat += 8;
            }
            Background::Greyhound => self.cash += 60,
        }
        if let Some(t) = crate::campaign::temperament_trait(identity.temperament)
            && !self.has_trait(t)
        {
            self.life.traits.push(t.into());
        }
        self.identity = identity;
    }

    pub fn rung(&self) -> Rung {
        match self.corners {
            0..=2 => Rung::Corner,
            3..=6 => Rung::Block,
            7..=14 => Rung::District,
            _ => Rung::City,
        }
    }

    /// The opening scenes must be answered before anything else. Other cards reached by `next`
    /// also have weight 0, so this goes by name.
    pub fn in_first_night(&self) -> bool {
        self.situation
            .as_deref()
            .is_some_and(|id| FIRST_NIGHT.contains(&id) || crate::legacy::is_keepsake_card(id))
    }

    /// A raid or the rivals are at the door: nothing else moves until the player answers.
    pub fn threat_at_door(&self) -> bool {
        matches!(
            self.situation.as_deref(),
            Some(RAID_DOOR | RIVALS_DOOR | crate::law::CASE_DOOR)
        )
    }

    fn has(&self, t: Trait) -> bool {
        self.crew.iter().any(|c| c.trait_ == t)
    }

    pub(crate) fn note(&mut self, tick: u64, text: Text, tone: Tone) {
        let text = self.says(&self.name_corner(text));
        self.noted += 1;
        self.ledger.push(Entry { tick, text, tone });
        if self.ledger.len() > LEDGER_KEEP {
            self.ledger.remove(0);
        }
    }

    pub(crate) fn apply(&mut self, tick: u64, effects: &[PEffect]) {
        for e in effects {
            match e {
                PEffect::Cash(n) => self.cash = (self.cash + n).max(0),
                PEffect::Heat(n) => {
                    let n = match self.identity.temperament {
                        Temperament::Cool if *n > 0 => n - 1,
                        Temperament::Hothead if *n > 0 => n + 1,
                        _ => *n,
                    };
                    self.heat = (self.heat as i16 + n).clamp(0, 100) as u8
                }
                PEffect::Respect(n) => self.respect += n,
                PEffect::Standing(n) => self.standing += n,
                PEffect::Corners(n) => {
                    for _ in 0..n.unsigned_abs() {
                        if *n > 0 {
                            self.gain_corner(tick);
                        } else {
                            self.lose_corner(None);
                        }
                    }
                }
                PEffect::Settle => self.settle(),
                PEffect::Hustle(n) => {
                    // Energy carried over the maximum is not lost to a good turn.
                    let most = self.hustle_max().max(self.hustle) as i16;
                    self.hustle = (self.hustle as i16 + *n as i16).clamp(0, most) as u8
                }
                PEffect::Recruit(name) => {
                    let m = first_night_member(name).unwrap_or(CrewMember::new(
                        name.clone(),
                        Trait::Loyal,
                        60,
                    ));
                    if !self.crew.iter().any(|c| c.name == m.name) {
                        self.crew.push(m);
                    }
                }
                PEffect::Lose(name) => {
                    self.crew.retain(|c| &c.name != name);
                    self.law.inside.retain(|i| &i.member.name != name);
                }
                PEffect::Law(n) => self.law_drop(tick, *n as usize),
                PEffect::Page => {
                    self.roll_page(tick, 1000);
                }
                PEffect::Foe(e) => self.foe_effect(tick, *e),
                PEffect::Raid => self.raid(tick),
                PEffect::RivalMove => self.rival_move(tick),
                PEffect::Cede => {
                    self.lose_corner(Some(Holder::Rival));
                }
                PEffect::CashShare(pct) => {
                    self.cash = (self.cash + self.cash * pct / 100).max(0);
                }
                // The life systems give these their meaning (see campaign.rs).
                PEffect::Health(_)
                | PEffect::Nerve(_)
                | PEffect::Heart(_)
                | PEffect::Arc(..)
                | PEffect::Bond(..)
                | PEffect::Trait(_)
                | PEffect::Prison(_)
                | PEffect::Death(_)
                | PEffect::Child
                | PEffect::Promote
                | PEffect::End(_) => self.life_effect(tick, e),
            }
        }
    }

    pub fn choose(
        &mut self,
        tick: u64,
        luck: u64,
        situation_id: &str,
        index: usize,
        played: Option<&crate::Played>,
    ) -> Result<Entry, GameError> {
        if self.situation.as_deref() != Some(situation_id) {
            return Err(GameError::NotYourSituation);
        }
        let s = situation(situation_id).ok_or(GameError::NotYourSituation)?;
        let Some(scene) = s.choices.get(index).and_then(|c| c.play) else {
            return self.resolve(tick, s, index, true);
        };
        let (won, bags) = self.scene_ends(luck, tick, scene, played)?;
        let entry = self.resolve(tick, s, index, won)?;
        self.cash += bags;
        Ok(entry)
    }

    /// Plays out a choice of a storylet the player is facing. `won` is how its game went, if it
    /// has one.
    pub(crate) fn resolve(
        &mut self,
        tick: u64,
        s: &Situation,
        index: usize,
        won: bool,
    ) -> Result<Entry, GameError> {
        if self.campaign_over() {
            return Err(GameError::CampaignOver);
        }
        let c = s.choices.get(index).ok_or(GameError::NoSuchChoice)?;
        if !self.open_choices(s)[index] {
            return Err(GameError::ChoiceClosed);
        }
        if self.cash < c.cost {
            return Err(GameError::CannotAfford);
        }
        if self.threat_at_door() {
            self.threat = None;
        }
        let (result, effects, flags) = match &c.lost {
            Some(l) if !won => (&l.result, &l.effects, &l.flags),
            _ => (&c.result, &c.effects, &c.flags),
        };
        // Name the corner now: the choice may settle the fight and forget which corner it was.
        let result = self.name_corner(result.clone());
        self.meet_speaker(tick, s);
        self.apply(tick, effects);
        for l in &c.later {
            self.scheduled.push(Due {
                due: tick + l.in_ticks,
                effects: l.effects.clone(),
                note: l.note.clone(),
                tone: l.tone,
                who: None,
            });
        }
        // Two flags move the bloodline's name instead of being kept.
        for f in flags {
            match f.as_str() {
                "family_name+1" => self.life.family_name = (self.life.family_name + 1).min(3),
                "family_name-1" => self.life.family_name = (self.life.family_name - 1).max(-3),
                _ => self.flags.push(f.clone()),
            }
        }
        if won {
            self.owe_echoes(tick, s, index);
        }
        if s.repeatable {
            self.life.answered.insert(s.id.clone(), tick);
        }
        let seen = format!("seen:{}", s.id);
        if !self.flags.contains(&seen) {
            self.flags.push(seen);
        }
        if crate::life::life_events().iter().any(|l| l.id == s.id) {
            self.headline(if s.arc.is_some() { 3 } else { 2 }, result.clone());
        }
        // A life that just ended has no next scene.
        self.situation = if self.campaign_over() || self.life.fallen.is_some() {
            None
        } else {
            self.turned_by_keepsake(c.next.clone())
        };
        self.last_situation = tick;
        self.after_choice(tick, s.weight > 0);
        self.note(tick, result, Tone::Plain);
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    pub fn act(&mut self, tick: u64, rng: &mut Rng, act: Act) -> Result<Entry, GameError> {
        if self.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        if act == Act::TakeCorner {
            return self.take_any(tick, rng);
        }
        if self.hustle < act.cost() {
            return Err(GameError::NoHustle);
        }
        self.hustle -= act.cost();
        self.actions += 1;
        let (text, tone) = match act {
            Act::Dice => {
                let take = rng.range(15, 70) + if self.has(Trait::Smart) { 15 } else { 0 };
                let take = self.sway("dice", take);
                self.apply(tick, &[PEffect::Heat(2)]);
                let knife = rng.range(1, 100) <= 15;
                if knife && self.has(Trait::Muscle) {
                    self.cash += take;
                    self.respect += 4;
                    (
                        tx(
                            format!(
                                "Dice on the stoop: ${take}. A sore loser pulled a knife; your muscle put it away. Respect up."
                            ),
                            format!(
                                "Dés sur le perron : {take} $. Un mauvais perdant a sorti un couteau ; ton gros bras l'a calmé. Respect en hausse."
                            ),
                        ),
                        Tone::Good,
                    )
                } else if knife {
                    let kept = (take - 30).max(0);
                    self.cash += kept;
                    self.respect -= 2;
                    (
                        tx(
                            format!(
                                "Dice went bad. A sore loser pulled a knife and walked off with part of the pot. You kept ${kept}."
                            ),
                            format!(
                                "Les dés ont mal tourné. Un mauvais perdant a sorti un couteau et filé avec une partie de la mise. Il te reste {kept} $."
                            ),
                        ),
                        Tone::Bad,
                    )
                } else {
                    self.cash += take;
                    (
                        tx(
                            format!("Dice on the stoop all night. You pocket ${take}."),
                            format!("Dés sur le perron toute la nuit. Tu empoches {take} $."),
                        ),
                        Tone::Good,
                    )
                }
            }
            Act::Collect => {
                if self.corners == 0 {
                    self.hustle += act.cost();
                    self.actions -= 1;
                    return Ok(Entry {
                        tick,
                        text: tx(
                            "Nothing to collect yet. Take a corner first.",
                            "Rien à encaisser pour l'instant. Prends d'abord un coin de rue.",
                        ),
                        tone: Tone::Plain,
                    });
                }
                // Small change on the side: the real money is each corner's weekly take.
                let take = self.corners as i64
                    * rng.range(10, 20)
                    * (4 + self.perks(Perk::CollectBonus) as i64)
                    / 4;
                let take = self.sway("bags", take);
                self.cash += take;
                self.apply(tick, &[PEffect::Heat(3), PEffect::Standing(-1)]);
                (
                    tx(
                        format!(
                            "Made the rounds on your {} corners. ${take} in envelopes.",
                            self.corners
                        ),
                        format!(
                            "Tournée de tes {} coins de rue. {take} $ en enveloppes.",
                            self.corners
                        ),
                    ),
                    Tone::Good,
                )
            }
            Act::Recruit => {
                let cost = self.recruit_cost();
                if !self.can_recruit() {
                    self.hustle += act.cost();
                    self.actions -= 1;
                    return Ok(Entry {
                        tick,
                        text: tx(
                            format!(
                                "Nobody worth trusting wants in yet. You need ${cost} and more corners to feed another mouth."
                            ),
                            format!(
                                "Personne de fiable ne veut entrer pour l'instant. Il faut {cost} $ et plus de coins pour nourrir une bouche de plus."
                            ),
                        ),
                        tone: Tone::Plain,
                    });
                }
                self.cash -= cost;
                let name = format!(
                    "{} {}",
                    FIRST[rng.range(0, 15) as usize],
                    LAST[rng.range(0, 15) as usize]
                );
                let trait_ = TRAITS[rng.range(0, 6) as usize];
                self.crew.push(CrewMember {
                    face: self.new_face(&name),
                    ..CrewMember::new(
                        name.clone(),
                        trait_,
                        50 + self.edge("welcome", LOYALTY) as u8,
                    )
                });
                (
                    tx(
                        format!("{name} is in. ${cost} and a handshake. ({trait_:?})"),
                        format!(
                            "{name} est dans le coup. {cost} $ et une poignée de main. ({trait_:?})"
                        ),
                    ),
                    Tone::Good,
                )
            }
            Act::TakeCorner => unreachable!("handled by take_any"),
            Act::LayLow => {
                let cool = if self.identity.temperament == Temperament::Careful {
                    -18
                } else {
                    -12
                } - self.edge("ghost", COOL.into()) as i16;
                self.apply(tick, &[PEffect::Heat(cool), PEffect::Standing(1)]);
                self.life.health = (self.life.health + 3).min(100);
                (
                    tx(
                        "You stayed off the street, helped Pops stock shelves. The heat cooled.",
                        "Tu es resté[|e] loin de la rue, tu as aidé Pops à remplir les rayons. Ça s'est calmé.",
                    ),
                    Tone::Plain,
                )
            }
        };
        self.after_act(tick, act, tone == Tone::Good);
        self.note(tick, text, tone);
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    /// One world tick for this player: hustle, income, heat, raids, rivals, consequences, new situations.
    pub fn tick(&mut self, tick: u64, rng: &mut Rng) {
        // A life that ended waits for the world to settle it; a finished campaign stands still.
        if self.life.fallen.is_some() || self.campaign_over() {
            return;
        }
        self.ensure_hood();
        if self.hustle < self.hustle_max() {
            self.hustle += 1;
        }
        self.bank_night(tick);
        // Three points a week (24 ticks): what you did last month still counts.
        if tick.is_multiple_of(8) {
            let cool = 1 + self.perks(Perk::CoolHead) as u8 + u8::from(self.owns("radio"));
            // It never cools below your profile: the more corners you hold, the more they look.
            let profile = self.profile();
            if self.heat > profile {
                self.heat = self.heat.saturating_sub(cool).max(profile);
            } else if self.heat < profile {
                self.heat += 1;
            }
        }

        self.threats(tick, rng);
        self.law_tick(tick);

        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.scheduled)
            .into_iter()
            .partition(|d| d.due <= tick);
        self.scheduled = later;
        for d in due {
            if let Some(who) = &d.who
                && !self.crew.iter().any(|m| &m.name == who)
            {
                continue;
            }
            self.apply(tick, &d.effects);
            self.note(tick, d.note, d.tone);
        }
        self.echo_tick(tick);
        self.foe_tick(tick);

        if self.situation.is_none()
            && tick >= self.last_situation + 4
            && rng.range(1, 100) <= 30
            && let Some(id) = self.draw_storylet(tick, rng)
            && !self.missed(tick, &id)
        {
            if crate::life::life_events().iter().any(|s| s.id == id) {
                self.life.story_next = tick + self.story_gap(tick) * crate::TICKS_PER_WEEK;
            }
            self.situation = Some(id);
            self.last_situation = tick;
        }

        self.progress_tick(tick);
        self.week_tick(tick);
    }

    /// The raid lands, unless the heat has cooled. A player who already took a loss is spared.
    fn raid(&mut self, tick: u64) {
        self.foe_remembers(tick, crate::Deed::Raid);
        let bare = self.heat + 10 < self.raid_floor() && !self.case_ready();
        if bare || self.losses > 0 {
            self.law_drop(tick, 2);
            self.note(
                tick,
                tx(
                    "The gang unit went through the stash house and left with nothing.",
                    "La brigade a fouillé la planque et repart les mains vides.",
                ),
                Tone::Good,
            );
            return;
        }
        // They used everything they had.
        self.law_drop(tick, usize::MAX);
        if self.has_safehouse() {
            let seized = self.sway("stash", self.seized(self.difficulty.raid_takes().0));
            self.cash -= seized;
            self.heat = 35;
            self.losses += 1;
            self.note(
                tick,
                tx(
                    format!("RAID. The gang unit found the stash house, not the safehouse. ${seized} seized, every corner kept."),
                    format!("DESCENTE. La brigade a trouvé la planque, pas la cache. {seized} $ saisis, tous tes coins gardés."),
                ),
                Tone::Bad,
            );
            return;
        }
        let seized = self.sway("stash", self.seized(self.difficulty.raid_takes().1));
        self.cash -= seized;
        let lost = self.lose_corner(Some(Holder::Open));
        self.heat = 35;
        self.losses += 1;
        let (en, fr) = lost.map_or(("one corner".into(), "un coin".into()), |c| {
            (c.name.en.clone(), c.name.fr.clone())
        });
        self.note(
            tick,
            tx(
                format!("RAID. The gang unit kicked in the stash house. ${seized} seized, and your crew scattered from {en}."),
                format!("DESCENTE. La brigade des gangs a enfoncé la planque. {seized} $ saisis, ton équipe s'est dispersée. Coin perdu : {fr}."),
            ),
            Tone::Bad,
        );
    }

    /// The rivals move on the weakest corner: it falls if the player is outnumbered.
    fn rival_move(&mut self, tick: u64) {
        if !self.outnumbered() || self.losses > 0 {
            self.apply(tick, &[PEffect::Respect(4)]);
            self.note(
                tick,
                tx(
                    "Your crew stood on the corner all night. The {rival} soldiers went home.",
                    "Ton équipe a tenu le coin toute la nuit. Les soldats de {rival} sont rentrés chez eux.",
                ),
                Tone::Good,
            );
            return;
        }
        let lost = self.lose_corner(Some(Holder::Rival));
        self.losses += 1;
        let (en, fr) = lost.map_or(("one of your corners".into(), "un coin".into()), |c| {
            (c.name.en.clone(), c.name.fr.clone())
        });
        self.note(
            tick,
            tx(
                format!("{{rival}} soldiers took {en}. Respect keeps corners."),
                format!("Coin perdu : {fr}. Des soldats de {{rival}} l'ont pris. Le respect garde les coins."),
            ),
            Tone::Bad,
        );
    }

    /// The attention the police pay to what you hold, whatever you do: 4 per corner, 36 at most.
    fn profile(&self) -> u8 {
        (self.corners * 4).min(36) as u8
    }

    fn outnumbered(&self) -> bool {
        self.corners >= 2 && self.respect < self.respect_needed()
    }

    /// The respect that keeps the rivals off the corners held.
    pub(crate) fn respect_needed(&self) -> i32 {
        let need = self.corners as i32 * self.difficulty.respect_per_corner();
        self.sway("guard", need.into()) as i32
    }

    fn threats(&mut self, tick: u64, rng: &mut Rng) {
        let floor = self.raid_floor();
        match self.threat {
            // A threat never lands on its own: when it is due and the danger still stands, it
            // waits at the door as a scene for the player to answer, even if they are away.
            Some(t) if t.due <= tick => {
                let standing = match t.kind {
                    ThreatKind::Raid => self.case_ready(),
                    ThreatKind::Rivals => self.outnumbered(),
                };
                if standing {
                    if self.situation.is_none() {
                        self.situation = Some(
                            match t.kind {
                                ThreatKind::Raid => self.raid_scene(tick),
                                ThreatKind::Rivals => RIVALS_DOOR,
                            }
                            .into(),
                        );
                        self.last_situation = tick;
                    }
                    return;
                }
                self.threat = None;
                let text = match t.kind {
                    ThreatKind::Raid => tx(
                        "The gang unit hit the stash house and found it empty. You moved in time.",
                        "La brigade a enfoncé la planque et l'a trouvée vide. Tu as bougé à temps.",
                    ),
                    ThreatKind::Rivals => tx(
                        "The {rival} soldiers looked at your crew and kept walking.",
                        "Les soldats de {rival} ont regardé ton équipe et ont passé leur chemin.",
                    ),
                };
                self.note(tick, text, Tone::Good);
            }
            None if self.heat >= floor
                // Rolled every tick, so about a third of the hot weeks at the line, most of them above.
                && rng.range(1, 40_000)
                    <= (self.heat as i64 - floor as i64 + 5) * self.difficulty.trouble() =>
            {
                self.stakeout(tick);
            }
            None if self.outnumbered()
                && !self.foe_quiet(tick)
                && rng.range(1, 100_000) <= 2 * self.difficulty.trouble() =>
            {
                self.threat = Some(Threat {
                    kind: ThreatKind::Rivals,
                    due: tick + THREAT_NOTICE,
                });
                self.note(
                    tick,
                    tx(
                        "{rival} soldiers keep walking past your corners, counting. Earn respect before they move.",
                        "Des soldats de {rival} passent devant tes coins et comptent. Gagne du respect avant qu'ils bougent.",
                    ),
                    Tone::Bad,
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::street_player;

    fn run(p: &mut Player, from: u64, ticks: u64) {
        for t in from..from + ticks {
            p.tick(t, &mut Rng::for_tick(7, t));
        }
    }

    #[test]
    fn a_due_threat_waits_at_the_door_instead_of_landing() {
        let mut p = street_player();
        p.situation = None;
        p.cash = 1000;
        p.heat = 95;
        p.losses = 0;
        p.law.fill(4);
        let corners = p.corners;
        p.threat = Some(Threat {
            kind: ThreatKind::Raid,
            due: 5,
        });
        let mut rng = Rng::for_tick(3, 3);
        for t in 5..20 {
            p.heat = 95;
            p.tick(t, &mut rng);
        }
        assert_eq!(p.situation.as_deref(), Some(RAID_DOOR));
        assert_eq!(p.corners, corners, "nothing lands while the player is away");
        assert!(p.cash >= 1000);
        assert_eq!(p.choose(21, 0, RAID_DOOR, 0, None).map(|_| ()), Ok(()));
        assert!(p.threat.is_none());
        assert!(p.cash < 1000);
    }

    #[test]
    fn a_choice_needs_its_cash() {
        let mut p = street_player();
        p.cash = 10;
        p.threat = Some(Threat {
            kind: ThreatKind::Raid,
            due: 0,
        });
        p.situation = Some(RAID_DOOR.into());
        assert_eq!(
            p.choose(1, 0, RAID_DOOR, 0, None),
            Err(GameError::CannotAfford)
        );
        assert!(p.choose(1, 0, RAID_DOOR, 1, None).is_ok());
    }

    #[test]
    fn a_raid_is_announced_before_it_lands() {
        let mut p = street_player();
        p.corners = 3;
        p.respect = 100;
        p.cash = 1_000;
        p.heat = 100;
        let mut t = 1;
        while p.threat.is_none() {
            assert_eq!(p.corners, 3, "lost a corner without a warning");
            p.heat = 100;
            run(&mut p, t, 1);
            t += 1;
        }
        assert_eq!(p.threat.unwrap().kind, ThreatKind::Raid);
        p.heat = 20;
        run(&mut p, t, 3);
        assert_eq!(p.corners, 3, "cooling off in time should dodge the raid");
    }

    #[test]
    fn nothing_is_lost_while_away() {
        let mut p = street_player();
        p.corners = 6;
        p.respect = 0;
        p.cash = 10_000;
        for t in 1..1000 {
            p.heat = p.heat.max(90);
            // Only a threat at the door may wait here, not the story.
            if !p.threat_at_door() {
                p.situation = None;
            }
            run(&mut p, t, 1);
        }
        assert_eq!(p.corners, 6, "a threat waits for the player's answer");
        let door = p
            .situation
            .clone()
            .expect("a threat is waiting at the door");
        assert!(door == RAID_DOOR || door == RIVALS_DOOR, "{door}");
        let ride_it_out = if door == RAID_DOOR { 2 } else { 0 };
        p.choose(1000, 0, &door, ride_it_out, None).unwrap();
        assert_eq!(p.corners, 5);
    }
}
