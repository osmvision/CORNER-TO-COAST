//! The Law's wall: what the police can prove. Heat is the temperature of the week; the wall is
//! what they remember.
//!
//! What the player does sometimes leaves a piece of evidence, more often when the heat is high.
//! Enough pieces make a case: the judge signs, the raid is announced, and it stands as long as the
//! wall is full. Taking one piece down is enough to kill the warrant.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::calendar::{TICKS_PER_WEEK, date_at};
use crate::hood::Holder;
use crate::identity::Temperament;
use crate::play::{Game, Opening, Played};
use crate::player::{
    CrewMember, Entry, GameError, PEffect, Player, RAID_DOOR, Stage, Threat, ThreatKind, Tone,
    Trait, tx,
};
use crate::rng::{Rng, fnv};
use crate::world::{Text, World};
use crate::{Difficulty, Upgrade};

/// The raid at the door once Brody is gone.
pub const CASE_DOOR: &str = "case_door";
/// Energy to break into the precinct.
pub const BREAK_IN: u8 = 2;
/// Over this heat, nothing goes cold.
pub const TOO_HOT: u8 = 60;
/// Under this one, it goes cold twice as fast.
pub const COLD: u8 = 30;
/// The wall never holds more than this.
const MOST: usize = 5;
/// How far the police are from asleep: the break-in is played as if it were this much hotter.
const ALERT: u8 = 25;
/// Loyalty it takes to go inside for somebody.
const FALL_LOYALTY: u8 = 50;
/// What the others think of it.
const FALL_PRICE: u8 = 6;
/// Under this loyalty, a night in a cell is enough.
const TALKS_UNDER: u8 = 35;
/// Brody walks this beat until then, unless the story takes him first.
const LAST_BRODY_YEAR: i32 = 1998;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Clue {
    Witness,
    Plate,
    /// One of the crew said too much.
    Talker,
    Ledger,
    Photo,
    /// More cash than any paper explains.
    Cash,
}

impl Clue {
    /// Weeks before it goes cold by itself, at an ordinary heat.
    fn trail(self) -> u8 {
        match self {
            Clue::Witness => 16,
            Clue::Plate => 12,
            Clue::Talker => 18,
            Clue::Ledger => 20,
            Clue::Photo => 14,
            Clue::Cash => 10,
        }
    }

    /// The people who can talk it away.
    pub fn fits(self) -> [Trait; 2] {
        match self {
            Clue::Witness | Clue::Talker => [Trait::Loyal, Trait::Smart],
            _ => [Trait::Smart, Trait::Careful],
        }
    }
}

/// What the player did to leave something behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub(crate) enum Cause {
    /// A place robbed, and one where it went wrong.
    Rob,
    Botched,
    /// A place taken by force in the fight for a city.
    Hit,
    /// A corner taken by force, and one that fought back.
    Corner,
    Lost,
    /// The patrol came in the middle of the round.
    Round,
    /// Hiding, and seen three times.
    Seen,
    /// The rival's money.
    Foe,
    /// So hot that the gang unit sits outside.
    Stakeout,
    Cash,
    Talk,
}

impl Cause {
    /// In percent, at a heat of 50.
    fn chance(self) -> i64 {
        match self {
            Cause::Rob => 34,
            Cause::Botched => 45,
            Cause::Hit => 14,
            Cause::Corner => 12,
            Cause::Lost => 18,
            Cause::Round => 35,
            Cause::Seen => 45,
            Cause::Foe => 14,
            Cause::Stakeout => 100,
            Cause::Cash => 5,
            Cause::Talk => 8,
        }
    }
}

/// A card on the wall.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    pub id: u32,
    pub kind: Clue,
    /// Starts small: "a waitress, Loretta Boone".
    pub title: Text,
    pub text: Text,
    pub place: Text,
    /// The person it names, if any.
    #[serde(default)]
    pub who: String,
    pub tick: u64,
    /// Weeks left before it goes cold.
    pub trail: u8,
    /// Somebody already tried to talk it away, and failed.
    #[serde(default)]
    pub deaf: bool,
}

/// Somebody doing time in the player's place. They are out of the crew until they come home.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Inside {
    pub member: CrewMember,
    pub until: u64,
}

/// Everything the police know, kept on the player.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CaseFile {
    pub board: Vec<Evidence>,
    pub inside: Vec<Inside>,
    /// Paid witnesses who will think again. The page never sees them.
    pub asleep: Vec<(u64, Evidence)>,
    /// The tick of the last break-in: they change the lock for a week.
    pub broke_in: Option<u64>,
    /// Cases that went all the way to the judge.
    pub cases: u32,
    ids: u32,
    rolls: u64,
    /// What the detective is saying, as a place in data/law.ron.
    said: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    Pay,
    Talk,
    /// One of the crew says it was them.
    Fall,
    /// Out of the precinct, at night.
    Steal,
    /// The one who talked leaves the crew.
    Cut,
}

impl Answer {
    pub const ALL: [Answer; 5] = [
        Answer::Pay,
        Answer::Talk,
        Answer::Fall,
        Answer::Steal,
        Answer::Cut,
    ];

    pub fn parse(s: &str) -> Option<Answer> {
        Answer::ALL.into_iter().find(|a| format!("{a:?}") == s)
    }
}

/// One way to take a card down, with everything it costs, said before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    pub answer: Answer,
    pub cash: i64,
    pub energy: u8,
    /// In percent; 100 always works.
    pub chance: u8,
    /// Weeks inside for the one who takes the fall.
    pub weeks: u8,
    /// The chance, in percent, that it comes back later.
    pub back: u8,
    /// Why not now.
    pub block: Option<Text>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Cop {
    Brody,
    Renner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
enum Wall {
    Empty,
    Few,
    Close,
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
enum Mood {
    Friend,
    Foe,
}

#[derive(Deserialize)]
struct Script {
    clues: Vec<Template>,
    lines: Vec<Line>,
}

#[derive(Deserialize)]
struct Template {
    kind: Clue,
    causes: Vec<Cause>,
    #[serde(default)]
    who: Vec<String>,
    title: Text,
    text: Text,
}

#[derive(Deserialize)]
struct Line {
    cop: Cop,
    #[serde(default)]
    state: Option<Wall>,
    #[serde(default)]
    mood: Option<Mood>,
    #[serde(default = "always")]
    years: (i32, i32),
    text: Text,
}

fn always() -> (i32, i32) {
    (0, 9999)
}

fn script() -> &'static Script {
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        ron::from_str(include_str!("../../../data/law.ron")).expect("data/law.ron is valid")
    })
}

/// The card behind `case#12`: the break-in is dealt and paid like any other short game.
pub fn parse_case(id: &str) -> Option<u32> {
    id.strip_prefix("case#")?.parse().ok()
}

fn put(text: &Text, key: &str, value: &str) -> Text {
    tx(text.en.replace(key, value), text.fr.replace(key, value))
}

impl Player {
    // ── What the page shows ──

    /// Who runs the wall this year.
    pub fn case_cop(&self, year: i32) -> Cop {
        let gone = (self.flags.iter()).any(|f| f == "brody_gone" || f == "brody_closed");
        if gone || year > LAST_BRODY_YEAR {
            Cop::Renner
        } else {
            Cop::Brody
        }
    }

    /// How many pieces make a case. Brody keeps one in his drawer for whoever owns him.
    pub fn case_needs(&self) -> usize {
        let base = if self.difficulty == Difficulty::Easy {
            5
        } else {
            4
        };
        let drawer = self.flags.iter().any(|f| f == "brody_owned")
            && !(self.flags.iter()).any(|f| f == "brody_gone" || f == "brody_closed");
        (base + usize::from(drawer)).min(MOST)
    }

    pub fn case_left(&self) -> usize {
        self.case_needs().saturating_sub(self.law.board.len())
    }

    pub fn case_ready(&self) -> bool {
        self.case_left() == 0
    }

    /// Weeks before a card goes cold as things stand; `None` while nothing does.
    pub fn case_cold_in(&self, e: &Evidence) -> Option<u8> {
        match self.cooling() {
            0 => None,
            n => Some(e.trail.div_ceil(n).max(1)),
        }
    }

    /// The people who would go inside for the player, the most loyal first.
    pub fn fall_guys(&self) -> Vec<&CrewMember> {
        let mut all: Vec<_> = (self.crew.iter())
            .filter(|m| m.away == 0 && !m.road && m.loyalty >= FALL_LOYALTY)
            .collect();
        all.sort_by_key(|m| std::cmp::Reverse(m.loyalty));
        all.truncate(4);
        all
    }

    /// The one who does the talking, if the crew has the right head for it.
    pub fn case_talker(&self, e: &Evidence) -> Option<&CrewMember> {
        let fits = e.kind.fits();
        (self.crew.iter())
            .filter(|m| m.up() && m.name != e.who && fits.contains(&m.trait_))
            .max_by_key(|m| m.loyalty)
    }

    /// Every way to take a card down.
    pub fn case_ways(&self, e: &Evidence, tick: u64) -> Vec<Way> {
        let kinds: &[Answer] = match e.kind {
            Clue::Witness => &[Answer::Pay, Answer::Talk, Answer::Steal],
            Clue::Plate | Clue::Photo => &[Answer::Pay, Answer::Fall, Answer::Steal],
            Clue::Ledger => &[Answer::Talk, Answer::Fall, Answer::Steal],
            Clue::Talker => &[Answer::Pay, Answer::Talk, Answer::Cut],
            Clue::Cash => &[Answer::Pay, Answer::Talk],
        };
        kinds.iter().map(|a| self.way(e, *a, tick)).collect()
    }

    fn way(&self, e: &Evidence, answer: Answer, tick: u64) -> Way {
        let mut w = Way {
            answer,
            cash: 0,
            energy: 0,
            chance: 100,
            weeks: 0,
            back: 0,
            block: None,
        };
        let heat = i64::from(self.heat);
        let temper = self.identity.temperament;
        let odds = self.difficulty.odds();
        match answer {
            Answer::Pay => {
                let asked = self.price(match e.kind {
                    Clue::Witness | Clue::Talker => 60,
                    Clue::Plate | Clue::Cash => 70,
                    Clue::Photo | Clue::Ledger => 90,
                });
                w.cash = self.sway("badge", asked);
                let back = match e.kind {
                    Clue::Witness => 35,
                    Clue::Photo => 20,
                    _ => 0,
                };
                w.back = (back * (100 + self.difficulty.trouble()) / 200) as u8;
            }
            Answer::Talk => {
                w.energy = 1;
                let close = match e.kind {
                    Clue::Witness => i64::from(self.life.heart) / 5,
                    Clue::Talker => 10,
                    _ => 0,
                };
                let c = 40
                    + if self.case_talker(e).is_some() { 25 } else { 0 }
                    + if temper == Temperament::Smooth { 10 } else { 0 }
                    + self.edge("tongue", crate::powers::ODDS)
                    + close
                    - heat / 4
                    + odds;
                w.chance = c.clamp(10, 90) as u8;
                w.block = e.deaf.then(|| {
                    tx(
                        "Already tried. The answer is still no.",
                        "Déjà essayé. C'est toujours non.",
                    )
                });
            }
            Answer::Fall => {
                w.weeks = match e.kind {
                    Clue::Plate => 8,
                    Clue::Photo => 12,
                    _ => 20,
                };
                w.block = self.fall_guys().is_empty().then(|| {
                    tx(
                        "Nobody is loyal enough to do that for you.",
                        "Personne n'est assez loyal pour faire ça pour toi.",
                    )
                });
            }
            Answer::Steal => {
                w.energy = BREAK_IN;
                let careful = self
                    .crew
                    .iter()
                    .any(|m| m.trait_ == Trait::Careful && m.up());
                let c = 62
                    + if careful { 10 } else { 0 }
                    + if temper == Temperament::Careful {
                        10
                    } else {
                        0
                    }
                    - heat / 3
                    + odds;
                w.chance = c.clamp(10, 85) as u8;
                w.block = (self.law.broke_in)
                    .is_some_and(|t| t + TICKS_PER_WEEK > tick)
                    .then(|| {
                        tx(
                            "They changed the lock this week.",
                            "Ils ont changé la serrure cette semaine.",
                        )
                    });
            }
            Answer::Cut => {}
        }
        if w.block.is_none() && self.hustle < w.energy {
            w.block = Some(tx(
                "Not enough energy this week.",
                "Plus assez d'énergie cette semaine.",
            ));
        }
        if w.block.is_none() && self.cash < w.cash {
            w.block = Some(tx("Not enough cash.", "Pas assez d'argent."));
        }
        w
    }

    /// What the detective says today. It changes every week and every time the wall does.
    pub fn case_line(&self, year: i32) -> Text {
        let all = &script().lines;
        let fits = |l: &&Line| self.line_fits(l, year);
        let line = (self.law.said)
            .and_then(|i| all.get(i as usize))
            .filter(fits)
            .or_else(|| all.iter().find(fits));
        line.map_or_else(Text::default, |l| self.says(&l.text))
    }

    fn line_fits(&self, l: &Line, year: i32) -> bool {
        let state = match self.case_left() {
            0 => Wall::Ready,
            _ if self.law.board.is_empty() => Wall::Empty,
            1 => Wall::Close,
            _ => Wall::Few,
        };
        let flag = |f: &str| self.flags.iter().any(|x| x == f);
        let bond = self.bond("brody");
        let mood = if bond <= -20 || flag("brody_cut") {
            Some(Mood::Foe)
        } else if bond >= 0 && (flag("brody_envelope") || flag("brody_owned")) {
            Some(Mood::Friend)
        } else {
            None
        };
        l.cop == self.case_cop(year)
            && l.state.is_none_or(|s| s == state)
            && l.mood.is_none_or(|m| Some(m) == mood)
            && (l.years.0..=l.years.1).contains(&year)
    }

    fn law_speaks(&mut self, tick: u64) {
        let year = date_at(tick).year;
        let last = self.law.said;
        let open: Vec<u16> = (script().lines.iter().enumerate())
            .filter(|(i, l)| Some(*i as u16) != last && self.line_fits(l, year))
            .map(|(i, _)| i as u16)
            .collect();
        if !open.is_empty() {
            let i = self.law_rng().range(0, open.len() as i64 - 1) as usize;
            self.law.said = Some(open[i]);
        }
    }

    // ── What gets pinned up ──

    /// The wall's own luck, so it shifts nobody else's.
    fn law_rng(&mut self) -> Rng {
        self.law.rolls += 1;
        Rng::for_tick(self.luck_seed ^ fnv(&self.id) ^ 0x4C41_5753, self.law.rolls)
    }

    /// What was just done may leave something behind. If it does, the player reads it in the same
    /// breath as the result.
    pub(crate) fn leave_clue(&mut self, tick: u64, cause: Cause, place: &Text, text: &mut Text) {
        if let Some(said) = self.clue(tick, cause, place) {
            text.en.push(' ');
            text.en.push_str(&said.en);
            text.fr.push(' ');
            text.fr.push_str(&said.fr);
        }
    }

    /// The same, somewhere on the player's own corners.
    pub(crate) fn leave_clue_home(&mut self, tick: u64, cause: Cause, text: &mut Text) {
        let place = self.some_corner();
        self.leave_clue(tick, cause, &place, text);
    }

    fn some_corner(&mut self) -> Text {
        let mine: Vec<String> = (self.hood.iter())
            .filter(|s| s.holder == Holder::You)
            .map(|s| s.id.clone())
            .collect();
        let i = self.law_rng().range(0, mine.len().max(1) as i64 - 1) as usize;
        mine.get(i)
            .and_then(|id| crate::hood::corner(id))
            .map_or_else(|| tx("Laundry Row", "Rue des Laveries"), |c| c.name.clone())
    }

    pub(crate) fn clue(&mut self, tick: u64, cause: Cause, place: &Text) -> Option<Text> {
        if self.in_first_night() || self.life.regent.is_some() || self.case_ready() {
            return None;
        }
        let young = if self.life.stage == Stage::Childhood {
            50
        } else {
            100
        };
        let chance = cause.chance() * (50 + i64::from(self.heat)) / 100
            * (100 + self.difficulty.trouble())
            / 200
            * young
            / 100;
        let mut rng = self.law_rng();
        if cause != Cause::Stakeout && rng.range(1, 100) > chance {
            return None;
        }
        let mut open: Vec<&Template> = (script().clues.iter())
            .filter(|t| t.causes.contains(&cause))
            .collect();
        // A wall of six different things reads better than four waitresses.
        let new = |t: &&Template| self.law.board.iter().all(|e| e.kind != t.kind);
        if open.iter().any(new) {
            open.retain(new);
        }
        let t = open.get(rng.range(0, open.len() as i64 - 1) as usize)?;
        let who = if cause == Cause::Talk {
            (self.crew.iter().min_by_key(|m| m.loyalty))?.name.clone()
        } else if t.who.is_empty() {
            String::new()
        } else {
            let free: Vec<&String> = (t.who.iter())
                .filter(|w| self.law.board.iter().all(|e| &e.who != *w))
                .collect();
            let i = rng.range(0, free.len().max(1) as i64 - 1) as usize;
            (*free.get(i)?).clone()
        };
        self.law.ids += 1;
        let e = Evidence {
            id: self.law.ids,
            kind: t.kind,
            title: self.says(&put(&t.title, "{who}", &who)),
            text: self.says(&put(&t.text, "{who}", &who)),
            place: self.says(place),
            who,
            tick,
            trail: t.kind.trail(),
            deaf: false,
        };
        Some(self.pin(tick, e))
    }

    /// Puts a card up, and says how close that makes it.
    fn pin(&mut self, tick: u64, e: Evidence) -> Text {
        let title = e.title.clone();
        self.law.board.push(e);
        self.law_speaks(tick);
        let (cop, n, needs) = (self.cop_name(tick), self.law.board.len(), self.case_needs());
        if self.sign(tick) {
            return tx(
                format!(
                    "{cop} pins it up: {}. That was the last one: the judge has signed.",
                    title.en
                ),
                format!(
                    "{cop} épingle ça : {}. C'était la dernière : le juge a signé.",
                    title.fr
                ),
            );
        }
        tx(
            format!("{cop} pins it up: {}. That's {n} of {needs}.", title.en),
            format!("{cop} épingle ça : {}. Ça fait {n} sur {needs}.", title.fr),
        )
    }

    fn cop_name(&self, tick: u64) -> &'static str {
        match self.case_cop(date_at(tick).year) {
            Cop::Brody => "Brody",
            Cop::Renner => "Renner",
        }
    }

    /// A full wall and nothing else pending: the raid is announced, with a whole week to answer.
    fn sign(&mut self, tick: u64) -> bool {
        if !self.case_ready() || self.threat.is_some() || self.in_prison() {
            return false;
        }
        self.threat = Some(Threat {
            kind: ThreatKind::Raid,
            due: (tick / TICKS_PER_WEEK + 2) * TICKS_PER_WEEK,
        });
        self.law.cases += 1;
        true
    }

    /// The gang unit is out all night because the player burns: they always bring something back.
    pub(crate) fn stakeout(&mut self, tick: u64) {
        let mut text = tx(
            "It is too hot: a van with no windows has been parked there for three nights.",
            "Ça chauffe trop : une camionnette sans vitres est garée là depuis trois nuits.",
        );
        let n = self.law.board.len();
        self.leave_clue_home(tick, Cause::Stakeout, &mut text);
        if self.law.board.len() > n {
            self.note(tick, text, Tone::Bad);
        }
    }

    /// The scene that waits when the warrant is due.
    pub(crate) fn raid_scene(&self, tick: u64) -> &'static str {
        match self.case_cop(date_at(tick).year) {
            Cop::Brody => RAID_DOOR,
            Cop::Renner => CASE_DOOR,
        }
    }

    // ── What comes down ──

    /// The oldest cards go, that many of them.
    pub(crate) fn law_drop(&mut self, tick: u64, n: usize) {
        let n = n.min(self.law.board.len());
        self.law.board.drain(..n);
        self.law_speaks(tick);
    }

    /// Takes a card down. A warrant does not survive it: `true` when there was one.
    fn unpin(&mut self, tick: u64, id: u32) -> bool {
        self.law.board.retain(|e| e.id != id);
        self.law_speaks(tick);
        let signed = (self.threat).is_some_and(|t| t.kind == ThreatKind::Raid);
        if signed && !self.case_ready() {
            self.threat = None;
        }
        signed && self.threat.is_none()
    }

    /// Weeks of trail every card loses this week.
    fn cooling(&self) -> u8 {
        match self.heat {
            // What is with the judge does not go cold.
            _ if self.case_ready() => 0,
            h if h >= TOO_HOT => 0,
            h if h >= COLD => 1,
            _ => 2,
        }
    }

    /// Every tick: a full wall goes to the judge. Every week: people come home, witnesses think
    /// again, cards go cold, and what the player lets lie around is found.
    pub(crate) fn law_tick(&mut self, tick: u64) {
        if self.sign(tick) {
            let cop = self.cop_name(tick);
            self.note(
                tick,
                tx(
                    format!(
                        "The wall is full. {cop} took it to the judge, and the judge has signed."
                    ),
                    format!("Le mur est plein. {cop} l'a montré au juge, et le juge a signé."),
                ),
                Tone::Bad,
            );
        }
        if !tick.is_multiple_of(TICKS_PER_WEEK) {
            return;
        }
        self.comes_home(tick);
        self.thinks_again(tick);
        let cooling = self.cooling();
        let (cold, warm): (Vec<_>, Vec<_>) = std::mem::take(&mut self.law.board)
            .into_iter()
            .map(|mut e| {
                e.trail = e.trail.saturating_sub(cooling);
                e
            })
            .partition(|e| e.trail == 0);
        self.law.board = warm;
        for e in cold {
            self.note(
                tick,
                tx(
                    format!("Off the wall: {}. It went cold.", e.title.en),
                    format!(
                        "Une pièce de moins au mur : {}. L'affaire a refroidi.",
                        e.title.fr
                    ),
                ),
                Tone::Good,
            );
        }
        // Old age and a cell have trouble enough.
        if self.life.stage != Stage::LastChapter && !self.in_prison() {
            self.loose_ends(tick);
        }
        self.law_speaks(tick);
    }

    fn loose_ends(&mut self, tick: u64) {
        let front = (self.hood.iter())
            .any(|s| s.holder == Holder::You && s.upgrade == Some(Upgrade::Front));
        let bank = tx("The savings bank", "La caisse d'épargne");
        let desk = tx("The precinct", "Le commissariat");
        if self.cash > self.stash_limit() * if front { 2 } else { 1 }
            && let Some(said) = self.clue(tick, Cause::Cash, &bank)
        {
            self.note(tick, said, Tone::Bad);
        }
        if (self.crew.iter()).any(|m| m.loyalty < TALKS_UNDER)
            && self.law.board.iter().all(|e| e.kind != Clue::Talker)
            && let Some(said) = self.clue(tick, Cause::Talk, &desk)
        {
            self.note(tick, said, Tone::Bad);
        }
    }

    fn thinks_again(&mut self, tick: u64) {
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.law.asleep)
            .into_iter()
            .partition(|(t, _)| *t <= tick);
        self.law.asleep = later;
        for (_, mut e) in due {
            if self.case_ready() || self.life.regent.is_some() {
                continue;
            }
            e.tick = tick;
            e.trail = e.kind.trail();
            e.text = if e.kind == Clue::Photo {
                tx(
                    "The same picture. There was a second print, and a second buyer.",
                    "La même photo. Il y avait un second tirage, et un second acheteur.",
                )
            } else {
                put(
                    &tx(
                        "Your money is spent. {who} thought again, and remembers everything now.",
                        "Ton argent est dépensé. {who} a réfléchi, et tout est revenu.",
                    ),
                    "{who}",
                    &e.who,
                )
            };
            let mut text = tx("You had paid for this one.", "Tu avais pourtant payé.");
            let said = self.pin(tick, e);
            text.en = format!("{} {}", said.en, text.en);
            text.fr = format!("{} {}", said.fr, text.fr);
            self.note(tick, text, Tone::Bad);
        }
    }

    /// Out of the crew and behind bars, in the player's place.
    fn goes_inside(&mut self, tick: u64, name: &str, weeks: u8) {
        let Some(i) = self.crew.iter().position(|m| m.name == name) else {
            return;
        };
        let member = self.crew.remove(i);
        self.law.inside.push(Inside {
            member,
            until: tick + u64::from(weeks) * TICKS_PER_WEEK,
        });
        for m in (self.crew.iter_mut()).filter(|m| m.trait_ != Trait::Loyal) {
            m.loyalty = m.loyalty.saturating_sub(FALL_PRICE);
        }
    }

    fn comes_home(&mut self, tick: u64) {
        let (out, still): (Vec<_>, Vec<_>) = std::mem::take(&mut self.law.inside)
            .into_iter()
            .partition(|i| i.until <= tick);
        self.law.inside = still;
        for Inside { mut member, .. } in out {
            if self.crew.iter().any(|m| m.name == member.name) {
                continue;
            }
            member.hurt = false;
            let name = member.name.clone();
            self.crew.push(member);
            self.note(
                tick,
                tx(
                    format!("{name} is out, and never said a word in there. The crew makes room on the stoop."),
                    format!("{name} est dehors, et n'a pas dit un mot là-dedans. L'équipe fait de la place sur le perron."),
                ),
                Tone::Good,
            );
        }
    }

    /// The case was against the one before: the heir starts with a clean wall.
    pub(crate) fn law_inherits(&mut self) {
        self.law.board.clear();
        self.law.asleep.clear();
    }

    fn card(&self, id: u32) -> Result<Evidence, GameError> {
        (self.law.board.iter())
            .find(|e| e.id == id)
            .cloned()
            .ok_or(GameError::StaleGame)
    }

    /// The way in, if it is open.
    fn open_way(&self, e: &Evidence, answer: Answer, tick: u64) -> Result<Way, GameError> {
        let way = (self.case_ways(e, tick).into_iter())
            .find(|w| w.answer == answer)
            .ok_or(GameError::CannotSpend)?;
        if self.hustle < way.energy {
            Err(GameError::NoHustle)
        } else if self.cash < way.cash {
            Err(GameError::CannotAfford)
        } else if way.block.is_some() {
            Err(GameError::CannotSpend)
        } else {
            Ok(way)
        }
    }

    /// Answers a card. `who` takes the fall, when that is the answer.
    pub(crate) fn answer_case(
        &mut self,
        tick: u64,
        id: u32,
        answer: Answer,
        who: &str,
    ) -> Result<Entry, GameError> {
        let e = self.card(id)?;
        let way = self.open_way(&e, answer, tick)?;
        if answer == Answer::Fall && self.fall_guys().iter().all(|m| m.name != who) {
            return Err(GameError::CannotSpend);
        }
        let mut rng = self.law_rng();
        let won = rng.range(1, 100) <= i64::from(way.chance);
        if answer == Answer::Steal {
            // On its own, a break-in goes as well as the odds say, and as quietly as luck allows.
            let clean = rng.range(1, 100) <= 50;
            let seen = match (won, clean) {
                (true, true) => 0,
                (true, false) => 1,
                (false, true) => 2,
                (false, false) => 3,
            };
            return Ok(self.broke_in(tick, &e, seen));
        }
        self.hustle -= way.energy;
        self.cash -= way.cash;
        self.actions += 1;
        if !won {
            if let Some(e) = self.law.board.iter_mut().find(|x| x.id == id) {
                e.deaf = true;
                e.trail += 4;
            }
            self.apply(tick, &[PEffect::Heat(2)]);
            return Ok(self.told(
                tick,
                tx(
                    "It went badly. The answer is no, and it will stay no. The card stays up.",
                    "Ça s'est mal passé. C'est non, et ça restera non. La carte reste au mur.",
                ),
                Tone::Bad,
            ));
        }
        if way.back > 0 && rng.range(1, 100) <= i64::from(way.back) {
            let wake = tick + rng.range(6, 14) as u64 * TICKS_PER_WEEK;
            self.law.asleep.push((wake, e.clone()));
        }
        let talker = self.case_talker(&e).map(|m| m.name.clone());
        let text = match answer {
            Answer::Pay => paid(&e, way.cash),
            Answer::Talk => talked(&e, talker.as_deref()),
            Answer::Fall => tx(
                format!(
                    "{who} walks into the precinct and says: it was me. {} weeks inside. The others count the empty chairs.",
                    way.weeks
                ),
                format!(
                    "{who} entre au commissariat et dit : c'était moi. {} semaines derrière les barreaux. Les autres comptent les chaises vides.",
                    way.weeks
                ),
            ),
            _ => tx(
                format!(
                    "{} takes the night bus, and the words go along. One chair less at the table.",
                    e.who
                ),
                format!(
                    "{} prend le car de nuit, et ses mots partent avec. Une chaise de moins à table.",
                    e.who
                ),
            ),
        };
        match answer {
            Answer::Fall => self.goes_inside(tick, who, way.weeks),
            Answer::Cut => self.crew.retain(|m| m.name != e.who),
            // Money and a good word mend more than a statement.
            _ => {
                if e.kind == Clue::Talker
                    && let Some(m) = self.crew.iter_mut().find(|m| m.name == e.who)
                {
                    m.loyalty = (m.loyalty + 15).min(100);
                }
            }
        }
        Ok(self.taken_down(tick, id, text))
    }

    fn taken_down(&mut self, tick: u64, id: u32, mut text: Text) -> Entry {
        if self.unpin(tick, id) {
            text.en.push_str(" No case, no warrant: the raid is off.");
            text.fr
                .push_str(" Plus de dossier, plus de mandat : la descente est annulée.");
        }
        self.gain_rep(tick, 6);
        self.told(tick, text, Tone::Good)
    }

    fn told(&mut self, tick: u64, text: Text, tone: Tone) -> Entry {
        self.note(tick, text, tone);
        self.ledger.last().cloned().expect("just written")
    }

    /// How a break-in ends, by how many times they saw the player.
    fn broke_in(&mut self, tick: u64, e: &Evidence, seen: u8) -> Entry {
        self.hustle -= BREAK_IN;
        self.actions += 1;
        self.law.broke_in = Some(tick);
        match seen {
            0 => self.taken_down(tick, e.id, tx(
                "In by the service door, out over the roofs. The card is in your pocket. The pin is still on the wall.",
                "Par la porte de service, puis par les toits. La carte est dans ta poche. La punaise est restée au mur.",
            )),
            1 => {
                self.apply(tick, &[PEffect::Heat(4)]);
                self.taken_down(tick, e.id, tx(
                    "You have the card. Somebody saw a shadow in the corridor, and the whole floor is awake.",
                    "Tu as la carte. Quelqu'un a vu une ombre dans le couloir, et tout l'étage est réveillé.",
                ))
            }
            2 => {
                self.apply(tick, &[PEffect::Heat(6)]);
                self.told(tick, tx(
                    "A flashlight on the stairs, twice. You leave with empty hands, but you leave.",
                    "Une lampe dans l'escalier, deux fois. Tu ressors les mains vides, mais tu ressors.",
                ), Tone::Bad)
            }
            _ => {
                self.apply(tick, &[PEffect::Heat(12), PEffect::Respect(-2)]);
                let mut text = tx(
                    "They saw your face, and now they know what you came for.",
                    "Ils ont vu ton visage, et maintenant ils savent ce que tu cherchais.",
                );
                let desk = tx("The precinct", "Le commissariat");
                self.leave_clue(tick, Cause::Seen, &desk, &mut text);
                self.told(tick, text, Tone::Bad)
            }
        }
    }
}

fn paid(e: &Evidence, cash: i64) -> Text {
    let who = &e.who;
    match e.kind {
        Clue::Witness => tx(
            format!(
                "${cash} and a week at the seaside for {who}. The statement says \"dark coat\" now, and nothing else."
            ),
            format!(
                "{cash} $ et une semaine à la mer pour {who}. La déposition dit « manteau sombre », et plus rien d'autre."
            ),
        ),
        Clue::Plate => tx(
            format!("${cash} to a clerk at the motor office. On the form, an 8 is a 3 now."),
            format!(
                "{cash} $ à un employé des cartes grises. Sur le formulaire, un 8 est devenu un 3."
            ),
        ),
        Clue::Talker => tx(
            format!(
                "${cash} in an envelope, and a long look. {who} signs a paper that says the opposite."
            ),
            format!(
                "{cash} $ dans une enveloppe, et un long regard. {who} signe un papier qui dit le contraire."
            ),
        ),
        Clue::Photo | Clue::Ledger => tx(
            format!("${cash} to the man with the camera. He burns the negative in your ashtray."),
            format!(
                "{cash} $ à l'homme à l'appareil photo. Il brûle le négatif dans ton cendrier."
            ),
        ),
        Clue::Cash => tx(
            format!("${cash} for a shoebox of receipts. On paper, you sell a lot of umbrellas."),
            format!(
                "{cash} $ pour une boîte de factures. Sur le papier, tu vends beaucoup de parapluies."
            ),
        ),
    }
}

fn talked(e: &Evidence, talker: Option<&str>) -> Text {
    let who = &e.who;
    let (en, fr) = talker.map_or(("you", "toi"), |n| (n, n));
    match e.kind {
        Clue::Witness => tx(
            format!(
                "A coffee with {who}, {en} across the table. By the end, nobody is so sure about that night."
            ),
            format!(
                "Un café avec {who}, {fr} en face. À la fin, cette nuit-là n'est plus très claire."
            ),
        ),
        Clue::Talker => tx(
            format!(
                "A long night with {who}, {en} by the door. In the morning the statement is withdrawn."
            ),
            format!(
                "Une longue nuit avec {who}, {fr} près de la porte. Au matin, la déposition est retirée."
            ),
        ),
        Clue::Ledger => tx(
            format!(
                "Every line explained, {en} at the counter: these are a grocer's orders. A very good grocer."
            ),
            format!(
                "Chaque ligne expliquée, {fr} au guichet : ce sont les commandes d'un épicier. Un très bon épicier."
            ),
        ),
        _ => tx(
            format!(
                "A dead uncle, a small house sold, {en} with the papers. The bank is satisfied."
            ),
            format!(
                "Un oncle mort, une petite maison vendue, {fr} avec les papiers. La banque est satisfaite."
            ),
        ),
    }
}

impl World {
    /// Takes a card down from the wall, or tries to.
    pub fn answer_case(
        &mut self,
        id: &str,
        card: u32,
        answer: Answer,
        who: &str,
    ) -> Result<Entry, GameError> {
        self.can_act(id, answer != Answer::Steal)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let entry = p.answer_case(tick, card, answer, who)?;
        p.mark_seen(tick);
        Ok(entry)
    }

    /// Deals the break-in: the hiding game, in a building full of police.
    pub(crate) fn break_in_open(&self, id: &str, card: u32) -> Result<Option<Opening>, GameError> {
        self.can_act(id, false)?;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        p.open_way(&p.card(card)?, Answer::Steal, self.tick)?;
        let (seed, _) = p.deal(self.seed ^ fnv(id), self.tick);
        Ok(Some(Opening {
            cost: BREAK_IN,
            seed,
            game: Game::Hide {
                heat: p.heat.saturating_add(ALERT).min(100),
                careful: p.identity.temperament == Temperament::Careful,
                precinct: true,
            },
        }))
    }

    pub(crate) fn break_in(
        &mut self,
        id: &str,
        card: u32,
        played: &Played,
    ) -> Result<Entry, GameError> {
        let opening = self.break_in_open(id, card)?;
        if opening.is_none_or(|o| o.seed != played.seed) {
            return Err(GameError::StaleGame);
        }
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let e = p.card(card)?;
        let entry = p.broke_in(tick, &e, played.seen.min(3));
        p.mark_seen(tick);
        Ok(entry)
    }
}

#[cfg(test)]
impl CaseFile {
    /// Fills the wall with that many plain cards.
    pub(crate) fn fill(&mut self, n: usize) {
        let kinds = [Clue::Witness, Clue::Plate, Clue::Photo, Clue::Ledger];
        for i in 0..n {
            self.ids += 1;
            self.board.push(Evidence {
                id: self.ids,
                kind: kinds[i % kinds.len()],
                title: tx("a card", "une carte"),
                text: Text::default(),
                place: Text::default(),
                who: String::new(),
                tick: 0,
                trail: 12,
                deaf: false,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::Outcome;
    use crate::{Act, Approach, starting_world};

    const ME: &str = "player-law-01";
    const WEEK: u64 = TICKS_PER_WEEK;

    fn mate(name: &str, trait_: Trait, loyalty: u8) -> CrewMember {
        CrewMember::new(name, trait_, loyalty)
    }

    fn world(seed: u64) -> World {
        let mut w = starting_world(seed).unwrap();
        w.join(ME, "Rosa", "", "philly").unwrap();
        let p = w.player_mut(ME).unwrap();
        p.situation = None;
        p.cash = 5_000;
        p.hustle = 6;
        p.heat = 40;
        p.crew = vec![
            mate("Lulu Reyes", Trait::Driver, 80),
            mate("Ray Coles", Trait::Smart, 60),
        ];
        w
    }

    fn me(w: &mut World) -> &mut Player {
        w.player_mut(ME).unwrap()
    }

    fn card(p: &Player, kind: Clue) -> u32 {
        p.law.board.iter().find(|e| e.kind == kind).unwrap().id
    }

    #[test]
    fn the_script_is_whole_in_both_languages() {
        let s = script();
        for t in &s.clues {
            for x in [&t.title, &t.text] {
                assert!(!x.en.is_empty() && !x.fr.is_empty());
                assert!(!x.en.contains('\u{2014}') && !x.fr.contains('\u{2014}'));
                assert_eq!(x.en.contains("{who}"), x.fr.contains("{who}"));
            }
            let named = t.title.en.contains("{who}") && t.kind != Clue::Talker;
            assert_eq!(named, !t.who.is_empty(), "{:?}", t.title);
        }
        use Cause::*;
        for c in [
            Rob, Botched, Hit, Corner, Lost, Round, Seen, Foe, Stakeout, Cash, Talk,
        ] {
            assert!(s.clues.iter().any(|t| t.causes.contains(&c)), "{c:?}");
        }
    }

    #[test]
    fn the_detective_always_has_another_line() {
        for (envelope, bond) in [(false, 0), (true, 10), (false, -40)] {
            for year in [1980, 1984, 1985, 1988, 1994, 1998, 1999, 2010] {
                for n in 0..=4 {
                    let mut p = crate::progress::street_player();
                    p.law.fill(n);
                    p.life.bonds.insert("brody".into(), bond);
                    if envelope {
                        p.flags.push("brody_envelope".into());
                    }
                    let tick = (0..)
                        .step_by(24)
                        .find(|t| date_at(*t).year == year)
                        .unwrap();
                    let mut last = Text::default();
                    for _ in 0..12 {
                        p.law_speaks(tick);
                        let line = p.case_line(year);
                        assert!(!line.en.is_empty());
                        assert_ne!(line, last, "{year}, {n} cards, bond {bond}");
                        last = line;
                    }
                }
            }
        }
    }

    #[test]
    fn a_robbery_leaves_a_named_card_and_more_often_when_it_is_hot() {
        let place = tx("Delmar's", "Delmar's");
        let left = |heat: u8| {
            let mut n = 0;
            for seed in 0..400 {
                let mut p = crate::progress::street_player();
                p.life.stage = Stage::CornerKid;
                p.luck_seed = seed;
                p.heat = heat;
                let mut text = tx("Done.", "Fait.");
                p.leave_clue(48, Cause::Rob, &place, &mut text);
                if let Some(e) = p.law.board.first() {
                    n += 1;
                    assert_eq!((&e.place, e.tick), (&place, 48));
                    assert!(text.en.contains(&e.title.en) && text.fr.contains(&e.title.fr));
                    assert!(text.en.ends_with("That's 1 of 4."), "{}", text.en);
                } else {
                    assert_eq!(text.en, "Done.");
                }
            }
            n
        };
        let (cold, hot) = (left(5), left(90));
        assert!((45..110).contains(&cold), "{cold}");
        assert!((150..250).contains(&hot), "{hot}");
    }

    #[test]
    fn a_full_wall_is_announced_and_one_card_less_calls_it_off() {
        let mut w = world(3);
        me(&mut w).law.fill(4);
        w.tick();
        let t = w.tick;
        let p = me(&mut w);
        let threat = p.threat.expect("the judge signed");
        assert_eq!(threat.kind, ThreatKind::Raid);
        assert!(threat.due >= t + WEEK, "a whole week to answer");
        assert_eq!(p.case_cold_in(&p.law.board[0]), None);
        let id = card(p, Clue::Plate);
        let e = w.answer_case(ME, id, Answer::Pay, "").unwrap();
        assert!(e.text.en.contains("the raid is off"), "{}", e.text.en);
        let p = me(&mut w);
        assert_eq!((p.threat, p.law.board.len()), (None, 3));
    }

    #[test]
    fn the_raid_uses_the_wall_up() {
        for (choice, left) in [(0, 3), (1, 2), (2, 0), (3, 0)] {
            let mut w = world(5);
            w.tick = WEEK * 60;
            let p = me(&mut w);
            p.life.age = 18;
            p.law.fill(4);
            p.situation = Some(RAID_DOOR.into());
            let cash = p.cash;
            w.choose(ME, RAID_DOOR, choice).unwrap();
            let p = me(&mut w);
            assert_eq!(p.law.board.len(), left, "choice {choice}");
            assert_eq!(p.in_prison(), choice == 3);
            assert_eq!(p.cash < cash, choice != 3);
        }
    }

    #[test]
    fn a_young_player_is_never_offered_a_cell() {
        let mut w = world(5);
        let p = me(&mut w);
        p.law.fill(4);
        p.situation = Some(RAID_DOOR.into());
        assert_eq!(w.choose(ME, RAID_DOOR, 3), Err(GameError::ChoiceClosed));
    }

    #[test]
    fn somebody_goes_inside_and_comes_home() {
        let mut w = world(8);
        me(&mut w).law.fill(2);
        let id = card(me(&mut w), Clue::Plate);
        assert!(w.answer_case(ME, id, Answer::Fall, "Nobody").is_err());
        w.answer_case(ME, id, Answer::Fall, "Lulu Reyes").unwrap();
        let p = me(&mut w);
        assert_eq!(p.law.board.len(), 1);
        assert!(p.crew.iter().all(|m| m.name != "Lulu Reyes"));
        assert_eq!(p.crew[0].loyalty, 60 - FALL_PRICE);
        let until = p.law.inside[0].until;
        p.law_tick(until - WEEK);
        assert_eq!(p.law.inside.len(), 1);
        p.law_tick(until);
        assert!(p.law.inside.is_empty());
        assert!(p.crew.iter().any(|m| m.name == "Lulu Reyes"));
    }

    #[test]
    fn talk_works_or_closes_that_door_for_good() {
        let (mut yes, mut no) = (0, 0);
        for seed in 0..40 {
            let mut w = world(seed);
            me(&mut w).law.fill(1);
            let id = card(me(&mut w), Clue::Witness);
            w.answer_case(ME, id, Answer::Talk, "").unwrap();
            let p = me(&mut w);
            assert_eq!(p.hustle, 5);
            if p.law.board.is_empty() {
                yes += 1;
            } else {
                no += 1;
                assert!(p.law.board[0].deaf);
                assert_eq!(
                    w.answer_case(ME, id, Answer::Talk, ""),
                    Err(GameError::CannotSpend)
                );
            }
        }
        assert!(yes > 15 && no > 4, "{yes} {no}");
    }

    #[test]
    fn a_paid_witness_can_think_again() {
        let back = (0..200)
            .filter(|seed| {
                let mut w = world(*seed);
                me(&mut w).law.fill(1);
                let id = card(me(&mut w), Clue::Witness);
                w.answer_case(ME, id, Answer::Pay, "").unwrap();
                let p = me(&mut w);
                assert!(p.law.board.is_empty(), "money always works at first");
                p.cash = 0;
                let Some((wake, _)) = p.law.asleep.first().cloned() else {
                    return false;
                };
                p.law_tick(wake);
                assert_eq!(p.law.board.len(), 1);
                assert!(p.law.asleep.is_empty());
                true
            })
            .count();
        assert!((45..95).contains(&back), "{back}");
    }

    #[test]
    fn a_break_in_is_played_like_any_other_game() {
        for (seen, cards, heat) in [(0, 3, 40), (1, 3, 43), (2, 4, 45), (9, 4, 51)] {
            let mut w = world(2);
            let p = me(&mut w);
            p.flags.push("brody_owned".into());
            p.law.fill(4);
            let target = format!("case#{}", card(me(&mut w), Clue::Photo));
            let open = w.play_open(ME, Act::LayLow, &target, Approach::Force);
            let open = open.unwrap().unwrap();
            assert!(matches!(
                open.game,
                Game::Hide {
                    heat: 65,
                    precinct: true,
                    ..
                }
            ));
            let mut played = Played {
                seed: open.seed ^ 1,
                seen,
                outcome: Outcome::Won,
                ..Played::default()
            };
            let act = |w: &mut World, g: &Played| {
                w.play_act(ME, Act::LayLow, &target, Approach::Force, g)
            };
            assert_eq!(act(&mut w, &played), Err(GameError::StaleGame));
            played.seed = open.seed;
            act(&mut w, &played).unwrap();
            let p = me(&mut w);
            assert!(p.law.board.len() >= cards, "seen {seen}");
            assert_eq!(
                p.law.board.len() > cards,
                seen > 3 && p.law.board.len() == 5
            );
            assert_eq!((p.heat, p.hustle), (heat, 4), "seen {seen}");
            // The lock is new for a week.
            if let Some(e) = p.law.board.first().cloned() {
                assert!(p.open_way(&e, Answer::Steal, 0).is_err());
            }
        }
    }

    #[test]
    fn on_its_own_a_break_in_follows_its_odds() {
        let (mut won, mut odds) = (0, 0);
        for seed in 0..300 {
            let mut w = world(seed);
            me(&mut w).law.fill(2);
            let p = me(&mut w);
            let e = p.law.board[1].clone();
            odds += u32::from(p.way(&e, Answer::Steal, 0).chance);
            w.answer_case(ME, e.id, Answer::Steal, "").unwrap();
            let p = me(&mut w);
            won += u32::from(p.law.board.iter().all(|x| x.id != e.id));
        }
        assert!((won * 100).abs_diff(odds) < 300 * 9, "{won} of 300, {odds}");
    }

    #[test]
    fn the_heat_keeps_a_card_warm() {
        for (heat, weeks) in [(10, Some(6)), (45, Some(12)), (80, None)] {
            let mut p = crate::progress::street_player();
            p.law.fill(1);
            p.heat = heat;
            assert_eq!(p.case_cold_in(&p.law.board[0]), weeks);
            for w in 1..=12 {
                p.law_tick(w * WEEK);
            }
            assert_eq!(p.law.board.is_empty(), weeks.is_some(), "heat {heat}");
        }
    }

    #[test]
    fn a_crew_member_who_left_you_talks() {
        let mut p = crate::progress::street_player();
        p.life.stage = Stage::Crew;
        p.heat = 60;
        p.crew = vec![mate("Ray Coles", Trait::Greedy, 10)];
        let week = (1..200).find(|w| {
            p.law_tick(w * WEEK);
            !p.law.board.is_empty()
        });
        assert!(week.is_some());
        let e = p.law.board[0].clone();
        assert_eq!((e.kind, &*e.who), (Clue::Talker, "Ray Coles"));
        p.answer_case(0, e.id, Answer::Cut, "").unwrap();
        assert!(p.crew.is_empty() && p.law.board.is_empty());
    }

    #[test]
    fn somebody_else_takes_the_wall_over() {
        let mut p = crate::progress::street_player();
        assert_eq!(p.case_cop(1998), Cop::Brody);
        assert_eq!(p.case_cop(1999), Cop::Renner);
        p.flags.push("brody_gone".into());
        assert_eq!(p.case_cop(1987), Cop::Renner);
        assert_eq!(p.raid_scene(0), CASE_DOOR);
        let s = crate::situation(CASE_DOOR).expect("in the data");
        assert_eq!(s.choices.len(), 4);
        p.situation = Some(CASE_DOOR.into());
        assert!(p.threat_at_door());
    }

    #[test]
    fn lives_from_before_the_wall_still_load() {
        let p = Player {
            law: ron::from_str("()").unwrap(),
            ..crate::progress::street_player()
        };
        assert_eq!(p.law, CaseFile::default());
        assert_eq!(p.case_left(), 4);
        assert!(!p.case_line(1981).en.is_empty());
    }
}
