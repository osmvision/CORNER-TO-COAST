//! The rival: one neighbouring boss, with a face, who is after the player until one of them falls.
//!
//! The feud follows a short script (`STEPS`), a beat every six to ten weeks: a taunt that quotes
//! what the player did, a week's warning naming a corner, a card at that corner, an offer, a
//! betrayal, a showdown. Left alone the rival grows stronger; every blow makes them weaker.
//! Nothing lands without a card to answer. All the words are in `data/nemesis.ron`.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::hood::{Holder, corner};
use crate::player::{GameError, PEffect, Player, Situation, Stage, Tone, tx};
use crate::progress::EventKind;
use crate::rng::{Rng, fnv};
use crate::world::{Text, World};
use crate::{TICKS_PER_WEEK, date_at};

/// Weeks a life goes on before the rival takes notice, and between two beats.
const NOTICE_WEEKS: u64 = 20;
const GAP: (i64, i64) = (6, 10);
/// How long a handshake holds, and a beaten player is left alone.
const TRUCE_WEEKS: u64 = 16;
const REST_WEEKS: u64 = 30;
/// At this strength or under, the next beat is the showdown.
pub const FOE_WEAK: u8 = 20;
const STRENGTH_MOST: u8 = 95;
/// Showdowns the player can lose before the rival is through with them.
const ROUNDS: u8 = 2;
/// Weeks between two of the player's own moves of the same kind.
const HIT_WEEKS: u64 = 4;
const TURN_WEEKS: u64 = 10;
const TURN_COST: i64 = 180;
const HIT_ENERGY: u8 = 2;

/// What the rival remembers the player for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Took,
    Held,
    Lost,
    Backed,
    Paid,
    Deal,
    Cheated,
    Refused,
    Robbed,
    Mole,
    Raid,
    Funeral,
    Beaten,
    Heir,
    HeirPlain,
    Any,
}

/// How a standoff over one of the rival's corners, or one of the player's, ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Standoff {
    Won,
    Lost,
    Backed,
}

/// What an answer to one of the rival's cards does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoeEffect {
    Stand,
    Pay,
    Yield,
    Deal,
    Refuse,
    Cheat,
    Burn,
    Fool,
    Mercy,
    Fight,
    Settle,
    Later,
}

/// Where the feud stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feud {
    /// Not noticed yet.
    #[default]
    Ahead,
    On,
    Won,
    Lost,
    Settled,
    /// Both grew too old for it.
    Faded,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub deed: Deed,
    /// The corner it was about, or empty.
    pub corner: String,
    pub at: u64,
}

/// A visit announced ahead.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Coming {
    pub corner: String,
    pub due: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nemesis {
    /// The gang they run.
    pub gang: String,
    /// A cast portrait.
    pub face: String,
    pub feud: Feud,
    pub step: u8,
    /// 0 to 100.
    pub strength: u8,
    /// The tick of the next beat.
    pub next: u64,
    pub coming: Option<Coming>,
    /// The latest thing they said, and when.
    pub line: Option<Text>,
    pub line_at: u64,
    pub deeds: Vec<Memory>,
    /// Lines already used, by their place in the data.
    pub said: Vec<u16>,
    pub truce: Option<u64>,
    /// When the player last hit their money, and last turned one of theirs.
    pub hit_at: Option<u64>,
    pub turned_at: Option<u64>,
    /// Someone inside talks: the next standoff is easier.
    pub inside: bool,
    /// The player hurt them since the last beat.
    pub hurt: bool,
    /// Showdowns lost.
    pub rounds: u8,
    /// The one the heir took over from.
    pub old: String,
    /// The corner the current line or card is about, and the year it speaks of.
    pub about: String,
    pub about_year: i32,
    pub beats: u32,
    /// How the corners stood at the last look, to notice what changed hands.
    pub saw: Vec<Holder>,
    pub dead: u8,
    /// The player broke a handshake once.
    pub reopened: bool,
    /// The last word of old age was said.
    pub echoed: bool,
    /// It ended with the last one to hold the name: someone else notices the heir.
    pub closed: bool,
}

/// What a beat looked like, for the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RivalBeat {
    Taunt,
    Warning,
    Held,
    Took,
    Hit,
    Won,
    Beaten,
    Settled,
    /// Long after.
    Echo,
}

/// The player's own moves against the rival.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoeMove {
    HitMoney,
    TurnMan,
}

impl FoeMove {
    pub const ALL: [FoeMove; 2] = [FoeMove::HitMoney, FoeMove::TurnMan];

    pub fn parse(s: &str) -> Option<FoeMove> {
        FoeMove::ALL.into_iter().find(|m| format!("{m:?}") == s)
    }
}

/// A move as the player sees it before committing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoeOption {
    pub what: FoeMove,
    pub cash: i64,
    pub energy: u8,
    pub chance: u8,
    /// Weeks before it can be tried again; 0 when it can be now.
    pub wait: u64,
}

#[derive(Deserialize)]
pub struct Boss {
    pub gang: String,
    pub name: String,
    faces: Vec<String>,
    hello: Text,
}

#[derive(Deserialize)]
struct Taunt {
    on: Deed,
    text: Text,
}

#[derive(Deserialize)]
struct Script {
    bosses: Vec<Boss>,
    taunts: Vec<Taunt>,
    warnings: Vec<Text>,
    held: Vec<Text>,
    took: Vec<Text>,
    robbed: Text,
    robbed_not: Text,
    won: Text,
    beaten: Text,
    lost: Text,
    settled: Text,
    reopened: Text,
    after_won: Text,
    after_settled: Text,
    after_lost: Text,
    old_won: Text,
    old_settled: Text,
    old_lost: Text,
    old_open: Text,
    faded: Text,
    cards: Vec<Situation>,
}

fn script() -> &'static Script {
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        ron::from_str(include_str!("../../../data/nemesis.ron")).expect("data/nemesis.ron is valid")
    })
}

/// The rival's own cards; found by `situation`, never drawn from the story's bag.
pub fn foe_cards() -> &'static [Situation] {
    &script().cards
}

pub fn foe_boss(gang: &str) -> Option<&'static Boss> {
    script().bosses.iter().find(|b| b.gang == gang)
}

pub(crate) const DOOR: &str = "foe_door";

/// One beat of the feud.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Hello,
    Taunt,
    Warn,
    Card(&'static str),
    /// The card that answers how the offer went.
    Turn,
}

const STEPS: [Step; 16] = [
    Step::Hello,
    Step::Taunt,
    Step::Warn,
    Step::Taunt,
    Step::Card("foe_offer"),
    Step::Turn,
    Step::Taunt,
    Step::Warn,
    Step::Taunt,
    Step::Taunt,
    Step::Warn,
    Step::Taunt,
    Step::Taunt,
    Step::Warn,
    Step::Taunt,
    Step::Card(SHOWDOWN),
];
const SHOWDOWN: &str = "foe_showdown";
const LAST: u8 = STEPS.len() as u8 - 1;
/// Where a second round, or a broken peace, picks the feud up again.
const AGAIN: u8 = 12;
/// Until the offer has been made and answered, no blow is enough to end it.
const EARLY: u8 = 11;

impl Nemesis {
    pub fn new(gang: &str, not_face: &str) -> Option<Nemesis> {
        let b = foe_boss(gang)?;
        let face = (b.faces.iter())
            .find(|f| *f != not_face)
            .or(b.faces.first())?;
        Some(Nemesis {
            gang: gang.into(),
            face: face.clone(),
            strength: 60,
            ..Nemesis::default()
        })
    }

    pub fn boss(&self) -> &'static str {
        foe_boss(&self.gang).map_or("", |b| &b.name)
    }

    /// The speaker of their cards: `foe`, the gang and the face.
    pub fn cast_id(&self) -> String {
        format!("foe:{}:{}", self.gang, self.face)
    }

    fn remember(&mut self, tick: u64, deed: Deed, corner: &str) {
        self.deeds.push(Memory {
            deed,
            corner: corner.into(),
            at: tick,
        });
        if self.deeds.len() > 12 {
            self.deeds.remove(0);
        }
    }

    fn shift(&mut self, by: i16) {
        self.strength = (self.strength as i16 + by).clamp(5, STRENGTH_MOST as i16) as u8;
        self.hurt |= by < 0;
    }

    /// One quiet stretch: no soldiers from this gang while it lasts.
    pub(crate) fn quiet(&self, tick: u64) -> bool {
        matches!(self.feud, Feud::Won | Feud::Settled) || self.truce.is_some_and(|t| tick < t)
    }

    /// The feud is on and they have introduced themselves.
    pub fn is_on(&self) -> bool {
        self.feud == Feud::On && self.step > 0
    }
}

impl Player {
    /// The gang next door gets its boss, once, when the life starts or an older save is read.
    pub(crate) fn meet_foe(&mut self, gang: &str) {
        if self.nemesis.is_none() {
            self.nemesis = Nemesis::new(gang, &self.identity.portrait);
        }
    }

    /// Corners that were the player's and that the rival's gang holds now.
    pub fn foe_holds(&self) -> Vec<&'static crate::Corner> {
        (self.hood.iter())
            .filter(|s| s.holder == Holder::Rival && self.flags.contains(&format!("took:{}", s.id)))
            .filter_map(|s| corner(&s.id))
            .collect()
    }

    /// Every corner their gang holds.
    pub fn foe_corners(&self) -> usize {
        (self.hood.iter())
            .filter(|s| s.holder == Holder::Rival)
            .count()
    }

    /// Fills in what only the engine knows about the rival.
    pub(crate) fn name_foe(&self, text: Text) -> Text {
        let (Some(n), true) = (&self.nemesis, text.en.contains("{foe")) else {
            return text;
        };
        let at = n.coming.as_ref().map_or(&n.about, |c| &c.corner);
        let (en, fr) = corner(at).map_or(("your corner", "Ton coin"), |c| (&c.name.en, &c.name.fr));
        let year = if n.about_year == 0 {
            self.life.year
        } else {
            n.about_year
        }
        .to_string();
        let chance = match self.situation.as_deref() {
            Some(SHOWDOWN) => self.foe_fight_chance(),
            _ => self.foe_stand_chance(),
        }
        .to_string();
        let old = if n.old.is_empty() { "?" } else { &n.old };
        // "de Elena" reads "d'Elena", and "que Augustine" reads "qu'Augustine".
        let fr_text = if n.boss().starts_with(['A', 'E', 'I', 'O', 'U']) {
            text.fr
                .replace("de {foe}", "d'{foe}")
                .replace("que {foe}", "qu'{foe}")
        } else {
            text.fr
        };
        let fill = |t: String, corner: &str| {
            // An English sentence that opens on "the overpass camp" still opens on a capital.
            let t = capital(&t, "{foe_corner}", corner);
            t.replace("{foe_corner}", corner)
                .replace("{foe_year}", &year)
                .replace("{foe_old}", old)
                .replace("{foe_chance}", &chance)
                .replace("{foe}", n.boss())
        };
        Text {
            en: fill(text.en, en),
            fr: fill(fr_text, fr),
        }
    }

    fn foe_rng(&self, tick: u64) -> Rng {
        let beats = self.nemesis.as_ref().map_or(0, |n| n.beats as u64);
        Rng::for_tick(
            fnv(&self.id) ^ 0xF0E ^ self.luck_seed,
            tick * 64 + beats + self.actions * 7,
        )
    }

    fn foe_muscle(&self) -> i64 {
        let up = self.crew.iter().filter(|m| m.up()).count() as i64;
        let muscle = self
            .crew
            .iter()
            .any(|m| m.trait_ == crate::Trait::Muscle && m.up());
        5 * up.min(6) + if muscle { 5 } else { 0 } + (self.respect as i64 / 5).clamp(0, 15)
    }

    /// The chance to keep the corner they came for.
    pub fn foe_stand_chance(&self) -> u8 {
        let n = self.nemesis.as_ref();
        let (strength, inside) = n.map_or((50, false), |n| (n.strength as i64, n.inside));
        (50 + self.foe_muscle() - strength / 2
            + if inside { 15 } else { 0 }
            + self.difficulty.odds())
        .clamp(15, 88) as u8
    }

    /// The chance to finish it at the county line.
    pub fn foe_fight_chance(&self) -> u8 {
        let n = self.nemesis.as_ref();
        let (strength, inside) = n.map_or((50, false), |n| (n.strength as i64, n.inside));
        (55 + self.foe_muscle() - strength * 3 / 5
            + if inside { 10 } else { 0 }
            + self.difficulty.odds())
        .clamp(15, 90) as u8
    }

    /// The feud needs the player's eyes: a visit is announced.
    pub(crate) fn foe_warned(&self) -> bool {
        self.nemesis.as_ref().is_some_and(|n| n.coming.is_some())
    }

    pub(crate) fn foe_quiet(&self, tick: u64) -> bool {
        self.nemesis.as_ref().is_some_and(|n| n.quiet(tick))
    }

    /// Something the rival will bring up later: a raid, a funeral.
    pub(crate) fn foe_remembers(&mut self, tick: u64, deed: Deed) {
        if let Some(n) = &mut self.nemesis {
            n.remember(tick, deed, "");
        }
    }

    /// A standoff over `id` just ended. `take` calls it for every attempt on one of their corners;
    /// the playable standoff may call it for the ones the player walked away from.
    pub(crate) fn foe_standoff(&mut self, tick: u64, id: &str, how: Standoff) {
        let theirs = self
            .spot(id)
            .is_some_and(|s| s.holder == Holder::Rival || s.was == Holder::Rival);
        let Some(n) = self.nemesis.as_mut().filter(|_| theirs) else {
            return;
        };
        match how {
            // The corner itself is noticed in `foe_sees`.
            Standoff::Won => {}
            Standoff::Lost => n.shift(3),
            Standoff::Backed => {
                n.remember(tick, Deed::Backed, id);
                n.shift(2);
            }
        }
    }

    /// Looks at the street again: what changed hands between the two of them, and who was buried.
    pub(crate) fn foe_sees(&mut self, tick: u64) {
        let Some(mut n) = self.nemesis.take() else {
            return;
        };
        let now: Vec<Holder> = self.hood.iter().map(|s| s.holder).collect();
        let mut broke = None;
        if n.saw.len() == now.len() {
            for ((was, is), s) in n.saw.clone().iter().zip(&now).zip(&self.hood) {
                match (was, is) {
                    (Holder::Rival, Holder::You) => {
                        n.remember(tick, Deed::Took, &s.id);
                        n.shift(-5);
                        broke = Some(s.id.clone());
                    }
                    (Holder::You, Holder::Rival) => n.remember(tick, Deed::Lost, &s.id),
                    _ => {}
                }
            }
        }
        n.saw = now;
        let dead = self.flags.iter().filter(|f| f.ends_with("_dead")).count() as u8;
        if dead > n.dead {
            n.remember(tick, Deed::Funeral, "");
        }
        n.dead = dead;
        if n.face == self.identity.portrait
            && let Some(b) = foe_boss(&n.gang)
            && let Some(f) = b.faces.iter().find(|f| **f != n.face)
        {
            n.face = f.clone();
        }
        // Taking from someone whose hand you shook starts it all again.
        // Once: after that the street has stopped believing in it, and old age ends it for good.
        let broke = broke.filter(|_| {
            let old = self.life.stage == Stage::LastChapter;
            n.quiet(tick) && n.feud != Feud::Won && !n.reopened && !old
        });
        if let Some(id) = &broke {
            n.feud = Feud::On;
            n.reopened = true;
            n.truce = None;
            n.step = AGAIN;
            n.next = tick + GAP.0 as u64 * TICKS_PER_WEEK;
            n.about.clone_from(id);
            n.shift(8);
        }
        self.nemesis = Some(n);
        if broke.is_some() {
            self.foe_says(tick, RivalBeat::Taunt, &script().reopened, Tone::Bad);
        }
    }

    /// They speak: in the Ledger, on their poster, and full face on the page.
    fn foe_says(&mut self, tick: u64, beat: RivalBeat, text: &Text, tone: Tone) {
        let text = self.says(&self.name_foe(text.clone()));
        let Some(n) = self.nemesis.as_mut() else {
            return;
        };
        n.beats += 1;
        n.line = Some(text.clone());
        n.line_at = tick;
        let (who, name) = (n.cast_id(), n.boss().to_owned());
        let said = if text.en.starts_with('"') {
            tx(
                format!("{name}: {}", text.en),
                format!("{name} : {}", text.fr),
            )
        } else {
            text.clone()
        };
        self.note(tick, said, tone);
        self.event(
            tick,
            EventKind::Rival {
                beat,
                who,
                name,
                text,
            },
        );
    }

    /// The feud, once a tick: a visit that is due, or the next beat when its time has come.
    pub(crate) fn foe_tick(&mut self, tick: u64) {
        self.foe_sees(tick);
        let Some(n) = &self.nemesis else { return };
        if self.life.stage == Stage::LastChapter {
            self.foe_grows_old(tick);
            return;
        }
        if self.in_prison()
            || self.life.regent.is_some()
            || self.threat.is_some()
            || self.situation.is_some()
            || self.life.stage == Stage::Childhood
        {
            return;
        }
        let gap = |rng: &mut Rng| rng.range(GAP.0, GAP.1) as u64 * TICKS_PER_WEEK;
        let mut rng = self.foe_rng(tick);
        match n.feud {
            Feud::Ahead => {
                let weeks = tick.saturating_sub(self.joined) / TICKS_PER_WEEK;
                if weeks < NOTICE_WEEKS || tick < n.next || (self.corners < 2 && weeks < 2 * 52) {
                    return;
                }
                let n = self.nemesis.as_mut().expect("just read");
                n.feud = Feud::On;
                n.next = tick;
            }
            Feud::On => {}
            // Long after: one word from them, then nothing until old age.
            Feud::Won | Feud::Settled | Feud::Lost => {
                if n.next != 0 && tick >= n.next {
                    let line = match n.feud {
                        Feud::Won => &script().after_won,
                        Feud::Settled => &script().after_settled,
                        _ => &script().after_lost,
                    };
                    self.nemesis.as_mut().expect("just read").next = 0;
                    self.foe_says(tick, RivalBeat::Echo, line, Tone::Plain);
                }
                return;
            }
            Feud::Faded => return,
        }
        let n = self.nemesis.as_mut().expect("just read");
        if let Some(c) = n.coming.clone() {
            if tick < c.due {
                return;
            }
            if self.holder(&c.corner) == Holder::You {
                self.foe_card(tick, DOOR);
            } else {
                // Someone else got there first.
                let n = self.nemesis.as_mut().expect("just read");
                n.coming = None;
            }
            return;
        }
        if tick < n.next {
            return;
        }
        let hurt = std::mem::take(&mut n.hurt);
        let up = match self.difficulty {
            crate::Difficulty::Easy => 3,
            crate::Difficulty::Medium => 5,
            crate::Difficulty::Hard => 8,
        };
        if !hurt && n.step > 0 {
            n.shift(up);
        }
        n.truce = None;
        n.next = tick + gap(&mut rng);
        if n.step > EARLY && n.strength <= FOE_WEAK {
            n.step = LAST;
        }
        let step = STEPS[n.step.min(LAST) as usize];
        n.step = (n.step + 1).min(LAST);
        match step {
            Step::Hello => {
                if let Some(b) = foe_boss(&n.gang) {
                    self.foe_says(tick, RivalBeat::Taunt, &b.hello, Tone::Bad);
                }
            }
            Step::Taunt => self.foe_taunts(tick, &mut rng),
            Step::Warn => {
                if self.foe_picks(tick, &mut rng) {
                    let all = &script().warnings;
                    let line = &all[rng.range(0, all.len() as i64 - 1) as usize];
                    self.foe_says(tick, RivalBeat::Warning, line, Tone::Bad);
                } else {
                    self.foe_taunts(tick, &mut rng);
                }
            }
            Step::Turn => {
                let deal = n.deeds.iter().rev().find_map(|m| match m.deed {
                    Deed::Deal => Some(true),
                    Deed::Refused | Deed::Cheated => Some(false),
                    _ => None,
                });
                if deal == Some(true) && self.foe_picks(tick, &mut rng) {
                    self.foe_card(tick, "foe_betrayal");
                } else {
                    self.foe_card(tick, "foe_mole");
                }
            }
            Step::Card(id) => self.foe_card(tick, id),
        }
    }

    fn foe_card(&mut self, tick: u64, id: &str) {
        self.situation = Some(id.into());
        self.last_situation = tick;
    }

    /// Picks the corner they come for next: one of theirs first, then the best payer.
    fn foe_picks(&mut self, tick: u64, rng: &mut Rng) -> bool {
        let mut held: Vec<(bool, i64, &str)> = (self.hood.iter())
            .filter(|s| s.holder == Holder::You)
            .filter_map(|s| corner(&s.id))
            .map(|c| (c.holder == Holder::Rival, c.take, c.id.as_str()))
            .collect();
        held.sort_unstable_by(|a, b| b.cmp(a));
        held.truncate(3);
        if held.is_empty() {
            return false;
        }
        let id = held[rng.range(0, held.len() as i64 - 1) as usize]
            .2
            .to_owned();
        let Some(n) = &mut self.nemesis else {
            return false;
        };
        n.about.clone_from(&id);
        n.coming = Some(Coming {
            corner: id,
            due: tick + TICKS_PER_WEEK,
        });
        true
    }

    /// The freshest thing worth quoting that has a line left, else something they simply say.
    fn foe_taunts(&mut self, tick: u64, rng: &mut Rng) {
        let Some(n) = &mut self.nemesis else { return };
        // A memory without a corner cannot use a line that names one.
        let left = |n: &Nemesis, d: Deed, placed: bool| -> Vec<usize> {
            (0..script().taunts.len())
                .filter(|i| {
                    let t = &script().taunts[*i];
                    t.on == d
                        && !n.said.contains(&(*i as u16))
                        && (placed || !t.text.en.contains("{foe_corner}"))
                })
                .collect()
        };
        let lines_for = |n: &Nemesis, m: &Memory| left(n, m.deed, !m.corner.is_empty());
        let i = (0..n.deeds.len())
            .rev()
            .find(|i| !lines_for(n, &n.deeds[*i]).is_empty());
        let deed = i.map(|i| n.deeds.remove(i));
        let mut lines = match &deed {
            Some(m) => lines_for(n, m),
            None => left(n, Deed::Any, false),
        };
        if lines.is_empty() {
            // Everything was said once: they start repeating themselves, as people do.
            n.said.clear();
            lines = left(n, Deed::Any, false);
        }
        if let Some(m) = &deed {
            n.about.clone_from(&m.corner);
            n.about_year = date_at(m.at).year;
        }
        let pick = lines[rng.range(0, lines.len() as i64 - 1) as usize];
        n.said.push(pick as u16);
        self.foe_says(
            tick,
            RivalBeat::Taunt,
            &script().taunts[pick].text,
            Tone::Bad,
        );
    }

    /// What the answer to one of their cards does.
    pub(crate) fn foe_effect(&mut self, tick: u64, e: FoeEffect) {
        let mut rng = self.foe_rng(tick);
        let (stand, fight) = (self.foe_stand_chance(), self.foe_fight_chance());
        let mut roll = |chance: u8| rng.range(1, 100) <= chance as i64;
        let (stood, won) = (roll(stand), roll(fight));
        let Some(n) = &mut self.nemesis else { return };
        let id = n.coming.take().map_or(n.about.clone(), |c| c.corner);
        n.about.clone_from(&id);
        let weeks = |w: u64| tick + w * TICKS_PER_WEEK;
        match e {
            FoeEffect::Stand => {
                n.inside = false;
                let line = |all: &'static [Text], beats: u32| &all[beats as usize % all.len()];
                if stood {
                    n.shift(-8);
                    n.remember(tick, Deed::Held, &id);
                    let text = line(&script().held, n.beats);
                    self.apply(tick, &[PEffect::Respect(4)]);
                    self.foe_says(tick, RivalBeat::Held, text, Tone::Good);
                } else {
                    n.shift(4);
                    let text = line(&script().took, n.beats);
                    self.foe_takes(&id);
                    self.apply(tick, &[PEffect::Respect(-2), PEffect::Nerve(-5)]);
                    self.foe_says(tick, RivalBeat::Took, text, Tone::Bad);
                }
            }
            FoeEffect::Pay => {
                n.shift(6);
                n.remember(tick, Deed::Paid, &id);
            }
            FoeEffect::Yield => {
                n.shift(3);
                n.remember(tick, Deed::Backed, &id);
                self.foe_takes(&id);
                if let Some(n) = &mut self.nemesis {
                    // They will quote the walk home, not the corner.
                    n.saw = self.hood.iter().map(|s| s.holder).collect();
                }
            }
            FoeEffect::Burn => {
                n.shift(-10);
                n.remember(tick, Deed::Robbed, &id);
                self.foe_takes(&id);
            }
            FoeEffect::Deal => {
                n.shift(4);
                n.remember(tick, Deed::Deal, "");
                n.truce = Some(weeks(TRUCE_WEEKS));
                n.next = weeks(TRUCE_WEEKS);
            }
            FoeEffect::Refuse => n.remember(tick, Deed::Refused, ""),
            FoeEffect::Cheat => {
                n.shift(-4);
                n.remember(tick, Deed::Cheated, "");
            }
            FoeEffect::Fool => {
                n.shift(-6);
                n.remember(tick, Deed::Mole, "");
            }
            FoeEffect::Mercy => n.shift(-3),
            FoeEffect::Fight => {
                n.inside = false;
                self.foe_showdown(tick, won);
            }
            FoeEffect::Settle => {
                n.feud = Feud::Settled;
                n.next = weeks(52);
                self.headline(4, script().settled.clone());
                self.foe_says(tick, RivalBeat::Settled, &script().settled, Tone::Plain);
            }
            FoeEffect::Later => {
                n.shift(8);
                n.remember(tick, Deed::Backed, "");
                // One more visit and one more word before they ask again.
                n.step = LAST - 2;
            }
        }
    }

    fn foe_takes(&mut self, id: &str) {
        if self.holder(id) != Holder::You {
            return;
        }
        // `lose_corner` gives up the contested one: point it here, then put the other fight back.
        let other = self.contested.replace(id.to_owned()).filter(|c| c != id);
        self.lose_corner(Some(Holder::Rival));
        if other.is_some() {
            self.contested = other;
            self.flags.push(crate::PUSHBACK.into());
        }
        self.losses = self.losses.max(1);
    }

    fn foe_showdown(&mut self, tick: u64, won: bool) {
        let weeks = |w: u64| tick + w * TICKS_PER_WEEK;
        if won {
            let n = self.nemesis.as_mut().expect("a showdown has a rival");
            n.feud = Feud::Won;
            n.strength = 0;
            n.next = weeks(52);
            // Their people go home: every corner they held in the neighbourhood is nobody's.
            for s in self.hood.iter_mut().filter(|s| s.holder == Holder::Rival) {
                s.was = Holder::Rival;
                s.holder = Holder::Open;
            }
            self.apply(tick, &[PEffect::Respect(10), PEffect::Nerve(8)]);
            self.headline(5, script().won.clone());
            self.foe_says(tick, RivalBeat::Won, &script().won, Tone::Good);
            self.gain_rep(tick, 40);
            return;
        }
        for _ in 0..2 {
            let mut rng = self.foe_rng(tick);
            if self.foe_picks(tick, &mut rng)
                && let Some(c) = self.nemesis.as_mut().and_then(|n| n.coming.take())
            {
                self.foe_takes(&c.corner);
            }
        }
        // It hurts, but nobody dies of the rival: the story keeps its own deaths.
        let hurt = (self.life.health as i16 - 15).clamp(0, 15);
        self.apply(tick, &[PEffect::Respect(-5), PEffect::Health(-hurt)]);
        let n = self.nemesis.as_mut().expect("a showdown has a rival");
        n.rounds += 1;
        n.about.clear();
        n.remember(tick, Deed::Beaten, "");
        let done = n.rounds >= ROUNDS;
        if done {
            n.feud = Feud::Lost;
            n.next = weeks(52);
        } else {
            n.step = AGAIN;
            // They take it easy after a win.
            n.strength = n.strength.min(60);
            n.next = weeks(REST_WEEKS);
        }
        let text = if done {
            &script().lost
        } else {
            &script().beaten
        };
        self.headline(4, text.clone());
        self.foe_says(tick, RivalBeat::Beaten, text, Tone::Bad);
    }

    /// The last chapter: the feud lets go, and years later one word of it comes back.
    fn foe_grows_old(&mut self, tick: u64) {
        let Some(n) = self.nemesis.as_mut().filter(|n| !n.echoed) else {
            return;
        };
        n.coming = None;
        if n.feud == Feud::On {
            n.feud = Feud::Faded;
            n.next = tick + 3 * 52 * TICKS_PER_WEEK;
            let text = self.name_foe(script().faded.clone());
            self.note(tick, text, Tone::Plain);
            return;
        }
        let years = self.life.year - crate::OLD_AGE_YEAR;
        let line = match n.feud {
            Feud::Ahead => return,
            Feud::Won => &script().old_won,
            Feud::Settled => &script().old_settled,
            Feud::Lost => &script().old_lost,
            Feud::On | Feud::Faded => &script().old_open,
        };
        if tick < n.next || years < 2 {
            return;
        }
        n.echoed = true;
        self.foe_says(tick, RivalBeat::Echo, line, Tone::Plain);
    }

    /// A new name on the door: an open feud goes on with the heir, a closed one stays closed.
    pub(crate) fn foe_inherits(&mut self, tick: u64, old: &str) {
        let Some(n) = &mut self.nemesis else { return };
        n.coming = None;
        n.old = old.into();
        if n.feud != Feud::On {
            n.closed = n.feud != Feud::Ahead;
            return;
        }
        n.truce = None;
        n.inside = false;
        n.hurt = false;
        n.next = tick + 4 * TICKS_PER_WEEK;
        n.step = n.step.clamp(1, AGAIN);
        // Taunt first, whatever was coming.
        if STEPS[n.step as usize] != Step::Taunt {
            n.step = if n.step < 4 { 1 } else { 6 };
        }
        let took = n.deeds.iter().rev().find(|m| m.deed == Deed::Took);
        let heir = took.map_or(
            Memory {
                deed: Deed::HeirPlain,
                corner: String::new(),
                at: tick,
            },
            |m| Memory {
                deed: Deed::Heir,
                ..m.clone()
            },
        );
        n.deeds = vec![heir];
        n.dead = self.flags.iter().filter(|f| f.ends_with("_dead")).count() as u8;
        n.saw = self.hood.iter().map(|s| s.holder).collect();
    }

    /// The player's own moves against the rival, with what each costs and its chance.
    pub fn foe_options(&self, tick: u64) -> Vec<FoeOption> {
        let Some(n) = self.nemesis.as_ref().filter(|n| n.is_on()) else {
            return Vec::new();
        };
        let wait = |last: Option<u64>, every: u64| {
            last.map_or(0, |t| {
                (t + every * TICKS_PER_WEEK)
                    .saturating_sub(tick)
                    .div_ceil(TICKS_PER_WEEK)
            })
        };
        let hit = 55 + self.foe_muscle() / 2 - n.strength as i64 / 4 + self.difficulty.odds();
        vec![
            FoeOption {
                what: FoeMove::HitMoney,
                cash: 0,
                energy: HIT_ENERGY,
                chance: hit.clamp(20, 85) as u8,
                wait: wait(n.hit_at, HIT_WEEKS),
            },
            FoeOption {
                what: FoeMove::TurnMan,
                cash: self.price(TURN_COST),
                energy: 1,
                chance: 100,
                wait: wait(n.turned_at, TURN_WEEKS),
            },
        ]
    }

    /// What a hit on their money brings when it works.
    pub fn foe_loot(&self) -> i64 {
        self.nemesis
            .as_ref()
            .map_or(0, |n| 40 + n.strength as i64 / 2)
    }

    fn foe_move(&mut self, tick: u64, what: FoeMove) -> Result<(), GameError> {
        let o = (self.foe_options(tick).into_iter())
            .find(|o| o.what == what && o.wait == 0)
            .ok_or(GameError::CannotSpend)?;
        if self.hustle < o.energy {
            return Err(GameError::NoHustle);
        }
        if self.cash < o.cash {
            return Err(GameError::CannotAfford);
        }
        self.hustle -= o.energy;
        self.cash -= o.cash;
        self.actions += 1;
        let won = self.foe_rng(tick).range(1, 100) <= o.chance as i64;
        let loot = self.foe_loot();
        let n = self.nemesis.as_mut().expect("it has options");
        match what {
            FoeMove::HitMoney => {
                n.hit_at = Some(tick);
                if won {
                    n.shift(-6);
                    n.remember(tick, Deed::Robbed, "");
                    self.apply(tick, &[PEffect::Cash(loot), PEffect::Heat(5)]);
                    let t = &script().robbed;
                    let text = tx(
                        t.en.replace("{n}", &loot.to_string()),
                        t.fr.replace("{n}", &loot.to_string()),
                    );
                    self.foe_says(tick, RivalBeat::Hit, &text, Tone::Good);
                    let place = tx("Their money room", "La caisse du rival");
                    if let Some(said) = self.clue(tick, crate::law::Cause::Foe, &place) {
                        self.note(tick, said, Tone::Bad);
                    }
                } else {
                    self.apply(tick, &[PEffect::Heat(5), PEffect::Respect(-1)]);
                    self.foe_says(tick, RivalBeat::Taunt, &script().robbed_not, Tone::Bad);
                }
                self.gain_rep(tick, 6);
            }
            FoeMove::TurnMan => {
                n.turned_at = Some(tick);
                n.inside = true;
                n.shift(-5);
                n.remember(tick, Deed::Mole, "");
                let weeks = n.next.saturating_sub(tick).div_ceil(TICKS_PER_WEEK).max(1);
                let next = match (n.coming.is_some(), STEPS[n.step.min(LAST) as usize]) {
                    (true, _) | (_, Step::Warn) => (
                        "they are choosing a corner of yours",
                        "ils choisissent un de tes coins",
                    ),
                    (_, Step::Card(SHOWDOWN)) => {
                        ("they want to finish it", "ils veulent en finir avec toi")
                    }
                    (_, Step::Turn) => (
                        "someone close to you is not what they seem",
                        "quelqu'un près de toi cache son jeu",
                    ),
                    _ => (
                        "nothing but talk for now",
                        "rien que des mots pour l'instant",
                    ),
                };
                let text = self.name_foe(tx(
                    format!(
                        "One of {{foe}}'s drivers talks to you now. The word from inside, for the next {weeks} weeks: {}.",
                        next.0
                    ),
                    format!(
                        "Un chauffeur de {{foe}} te parle, maintenant. Ce qu'on dit chez eux, pour les {weeks} semaines à venir : {}.",
                        next.1
                    ),
                ));
                self.note(tick, text, Tone::Good);
            }
        }
        Ok(())
    }
}

/// `text` with a capital on the corner's name wherever it opens a sentence or a quote.
fn capital(text: &str, mark: &str, name: &str) -> String {
    let mut chars = name.chars();
    let Some(first) = chars.next().filter(|c| c.is_lowercase()) else {
        return text.to_owned();
    };
    let big: String = first.to_uppercase().chain(chars).collect();
    let mut out = String::with_capacity(text.len() + name.len());
    let mut rest = text;
    while let Some(i) = rest.find(mark) {
        out.push_str(&rest[..i]);
        let opens = matches!(
            out.trim_end().chars().last(),
            None | Some('"' | '.' | '?' | '!' | '«')
        );
        out.push_str(if opens { &big } else { name });
        rest = &rest[i + mark.len()..];
    }
    out + rest
}

impl World {
    /// The gang next door to `city`: the owner of the nearest city that has a boss with a name.
    pub(crate) fn neighbour(&self, city: &str, not: &str) -> Option<String> {
        let c = self.cities.iter().find(|c| c.id == city)?;
        let far = |o: &crate::City| {
            let x = (o.lon - c.lon) * c.lat.to_radians().cos();
            x.hypot(o.lat - c.lat)
        };
        self.cities
            .iter()
            .filter(|o| o.owner != c.owner && o.owner != not && foe_boss(&o.owner).is_some())
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|o| o.owner.clone())
    }

    /// Gives every player without one their rival: new lives, saves from before the feud, and an
    /// heir whose predecessor's feud is over, who is noticed by the next gang along.
    pub(crate) fn meet_foes(&mut self) {
        for i in 0..self.players.len() {
            let p = &self.players[i];
            let (last, old) = match &p.nemesis {
                Some(n) if n.closed && p.life.stage != Stage::LastChapter => (&*n.gang, &*n.old),
                Some(_) => continue,
                None => ("", ""),
            };
            if let Some(gang) = self.neighbour(&p.city, last) {
                let old = old.to_owned();
                let weeks = 40 * TICKS_PER_WEEK;
                let next = if old.is_empty() { 0 } else { self.tick + weeks };
                let p = &mut self.players[i];
                p.nemesis = None;
                p.meet_foe(&gang);
                if let Some(n) = &mut p.nemesis {
                    (n.old, n.next) = (old, next);
                    n.dead = p.flags.iter().filter(|f| f.ends_with("_dead")).count() as u8;
                }
            }
        }
    }

    /// The player moves against the rival.
    pub fn foe_move(&mut self, id: &str, what: FoeMove) -> Result<(), GameError> {
        self.can_act(id, false)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        if p.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        p.foe_move(tick, what)?;
        p.mark_seen(tick);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::street_player;
    use crate::{Difficulty, Event, corners, starting_world};

    fn holder(p: &mut Player, id: &str, h: Holder) {
        p.ensure_hood();
        let s = p.hood.iter_mut().find(|s| s.id == id).unwrap();
        s.was = s.holder;
        s.holder = h;
        p.corners = p.owned() as u32;
    }

    /// Someone with corners in 1981, whom Big Moe has been watching.
    fn watched() -> Player {
        let mut p = street_player();
        p.life.stage = Stage::CornerKid;
        p.life.year = 1981;
        p.meet_foe("harbor");
        for id in ["stoop", "kim", "dock9"] {
            holder(&mut p, id, Holder::You);
        }
        p.flags.push("took:dock9".into());
        p.foe_sees(1);
        p.close_goals(1, true);
        p
    }

    /// Lets time pass until something of the feud waits for an answer or `until` is reached.
    fn wait(p: &mut Player, from: u64, until: u64) -> u64 {
        for t in from..until {
            p.foe_tick(t);
            if p.situation.is_some() {
                return t;
            }
        }
        until
    }

    fn beats(p: &Player) -> Vec<(u64, RivalBeat)> {
        (p.events.iter())
            .filter_map(|e: &Event| match &e.kind {
                EventKind::Rival { beat, .. } => Some((e.tick, *beat)),
                _ => None,
            })
            .collect()
    }

    fn answer(p: &mut Player, tick: u64, with: FoeEffect) {
        let id = p.situation.clone().expect("a card");
        let s = crate::situation(&id).expect("a real card");
        let i = (s.choices.iter())
            .position(|c| c.effects.contains(&PEffect::Foe(with)))
            .unwrap_or_else(|| panic!("{id} has no {with:?}"));
        p.cash += s.choices[i].cost;
        p.choose(tick, 0, &id, i, None).unwrap();
    }

    #[test]
    fn the_words_hold_together() {
        let s = script();
        for b in &s.bosses {
            assert!(b.faces.len() > 1, "{}", b.gang);
            for f in &b.faces {
                assert!(crate::PORTRAITS.contains(&f.as_str()), "{f}");
            }
        }
        let plain = [
            &s.robbed,
            &s.robbed_not,
            &s.won,
            &s.beaten,
            &s.lost,
            &s.settled,
            &s.reopened,
            &s.after_won,
            &s.after_settled,
            &s.after_lost,
            &s.old_won,
            &s.old_settled,
            &s.old_lost,
            &s.old_open,
            &s.faded,
        ];
        let lines = (s.taunts.iter().map(|t| &t.text))
            .chain(s.bosses.iter().map(|b| &b.hello))
            .chain(s.warnings.iter().chain(&s.held).chain(&s.took))
            .chain(plain)
            .chain(s.cards.iter().flat_map(|c| {
                let of = |x: &'static crate::player::Choice| [&x.label, &x.hint, &x.result];
                [&c.title, &c.body]
                    .into_iter()
                    .chain(c.choices.iter().flat_map(of))
            }));
        for t in lines {
            for x in [&t.en, &t.fr] {
                let words = x.split_whitespace().count();
                assert!((1..=45).contains(&words), "{words} words: {x}");
                assert!(!x.contains('\u{2014}') && !x.contains("**"), "{x}");
            }
            for mark in ["{foe_corner}", "{foe_year}", "{foe_old}", "{foe_chance}"] {
                assert_eq!(t.en.contains(mark), t.fr.contains(mark), "{}", t.en);
            }
        }
        // Every warning names its corner, and every card has a way out without money.
        assert!(s.warnings.iter().all(|w| w.en.contains("{foe_corner}")));
        for c in &s.cards {
            assert!(c.choices.iter().any(|x| x.cost == 0), "{}", c.id);
        }
        for (i, step) in STEPS.iter().enumerate() {
            if let Step::Card(id) = step {
                assert!(crate::situation(id).is_some(), "step {i}");
            }
        }
    }

    #[test]
    fn every_city_has_a_neighbour_with_a_face() {
        let w = starting_world(3).unwrap();
        for c in &w.cities {
            let gang = w.neighbour(&c.id, "").unwrap_or_else(|| panic!("{}", c.id));
            assert_ne!(gang, c.owner);
            assert_ne!(w.neighbour(&c.id, &gang).unwrap(), gang);
            for face in crate::PORTRAITS {
                assert_ne!(Nemesis::new(&gang, face).unwrap().face, face);
            }
        }
    }

    #[test]
    fn a_visit_is_announced_a_week_ahead_and_waits_for_an_answer() {
        let mut p = watched();
        let t = wait(&mut p, 1, 200 * TICKS_PER_WEEK);
        assert_eq!(p.situation.as_deref(), Some("foe_door"));
        let seen = beats(&p);
        let (warned, beat) = *seen.last().unwrap();
        assert_eq!(beat, RivalBeat::Warning);
        assert_eq!(t - warned, TICKS_PER_WEEK);
        let id = p.nemesis.as_ref().unwrap().about.clone();
        let name = &corner(&id).unwrap().name;
        assert!(
            p.nemesis
                .as_ref()
                .unwrap()
                .line
                .as_ref()
                .unwrap()
                .fr
                .contains(&name.fr)
        );
        // However long they are away, nothing is lost before the answer.
        for t in t..t + 90 * TICKS_PER_WEEK {
            p.foe_tick(t);
        }
        assert_eq!((p.corners, p.holder(&id)), (3, Holder::You));
        answer(&mut p, t, FoeEffect::Yield);
        assert_eq!((p.corners, p.holder(&id)), (2, Holder::Rival));
        // And they quote it afterwards.
        wait(&mut p, t + 1, t + 11 * TICKS_PER_WEEK);
        let line = p.nemesis.as_ref().unwrap().line.clone().unwrap();
        assert!(
            line.en.contains("hands in your pockets") || line.en.contains("Backing off"),
            "{}",
            line.en
        );
    }

    #[test]
    fn they_remember_the_corner_by_name() {
        let mut p = watched();
        holder(&mut p, "barber", Holder::You);
        let before = p.nemesis.as_ref().unwrap().strength;
        p.foe_sees(700);
        assert_eq!(p.nemesis.as_ref().unwrap().strength, before - 5);
        let mut rng = Rng::for_tick(1, 1);
        p.nemesis.as_mut().unwrap().said = vec![1, 2, 3];
        p.foe_taunts(800, &mut rng);
        let line = p.nemesis.as_ref().unwrap().line.clone().unwrap();
        assert!(
            line.en.starts_with("\"Shorty's barbershop, 1980"),
            "{}",
            line.en
        );
    }

    #[test]
    fn beats_leave_room_to_breathe() {
        let mut p = watched();
        let mut at = Vec::new();
        for t in 1..220 * TICKS_PER_WEEK {
            let before = p.nemesis.as_ref().unwrap().beats;
            p.foe_tick(t);
            if p.nemesis.as_ref().unwrap().beats > before {
                at.push(t / TICKS_PER_WEEK);
            }
            if let Some(id) = p.situation.clone() {
                let with = match id.as_str() {
                    "foe_door" => FoeEffect::Pay,
                    "foe_offer" => FoeEffect::Refuse,
                    "foe_mole" => FoeEffect::Mercy,
                    _ => FoeEffect::Settle,
                };
                answer(&mut p, t, with);
            }
        }
        assert!(at.len() >= 11, "{at:?}");
        for w in at.windows(2) {
            assert!(w[1] - w[0] >= 5, "{at:?}");
        }
        assert_eq!(p.nemesis.as_ref().unwrap().feud, Feud::Settled);
    }

    #[test]
    fn a_win_empties_their_corners_and_ends_it() {
        let mut p = watched();
        p.foe_showdown(5000, true);
        assert_eq!(p.nemesis.as_ref().unwrap().feud, Feud::Won);
        assert!(p.foe_quiet(9000) && p.foe_corners() == 0);
        assert!(p.foe_options(9000).is_empty());
        assert_eq!(p.holder("dock9"), Holder::You);
        // One word a year later, then nothing.
        wait(&mut p, 5001, 5000 + 300 * TICKS_PER_WEEK);
        assert_eq!(beats(&p).last().unwrap().1, RivalBeat::Echo);
        assert_eq!(beats(&p).len(), 2);
    }

    #[test]
    fn two_lost_showdowns_end_it_the_other_way_and_never_kill() {
        let mut p = watched();
        p.life.health = 12;
        p.foe_showdown(5000, false);
        assert_eq!(
            (p.corners, p.nemesis.as_ref().unwrap().feud),
            (1, Feud::Ahead)
        );
        p.foe_showdown(9000, false);
        assert_eq!(
            (p.corners, p.nemesis.as_ref().unwrap().feud),
            (0, Feud::Lost)
        );
        assert!(p.life.health > 0 && p.life.fallen.is_none());
    }

    #[test]
    fn a_broken_handshake_starts_it_again() {
        let mut p = watched();
        let n = p.nemesis.as_mut().unwrap();
        (n.feud, n.step) = (Feud::Settled, LAST);
        holder(&mut p, "overpass", Holder::You);
        p.foe_sees(6000);
        let n = p.nemesis.as_ref().unwrap();
        assert_eq!(n.feud, Feud::On);
        assert!(n.line.as_ref().unwrap().en.contains("the overpass camp"));
    }

    #[test]
    fn the_heir_inherits_an_open_feud() {
        let mut p = watched();
        let n = p.nemesis.as_mut().unwrap();
        (n.feud, n.step) = (Feud::On, 5);
        assert!(!n.closed);
        n.remember(900, Deed::Took, "dock9");
        p.foe_inherits(5000, "Rosa Vance");
        wait(&mut p, 5001, 5000 + 6 * TICKS_PER_WEEK);
        let line = p.nemesis.as_ref().unwrap().line.clone().unwrap();
        assert!(
            line.en.contains("Rosa Vance took Loading dock 9"),
            "{}",
            line.en
        );
        // Old age ends it, and says so once more years later.
        p.situation = None;
        p.life.stage = Stage::LastChapter;
        p.life.year = 2007;
        let t = 24 * 365 * 27 / 7;
        let n = beats(&p).len();
        for t in t..t + 6 * 52 * TICKS_PER_WEEK {
            p.foe_tick(t);
        }
        assert_eq!(p.nemesis.as_ref().unwrap().feud, Feud::Faded);
        assert_eq!(beats(&p).len(), n + 1);
        assert!(p.situation.is_none());
    }

    #[test]
    fn the_player_always_has_a_move() {
        let mut p = watched();
        p.cash = 5_000;
        let n = p.nemesis.as_mut().unwrap();
        (n.feud, n.step, n.strength) = (Feud::On, 4, 60);
        p.hustle = 6;
        p.foe_move(900, FoeMove::TurnMan).unwrap();
        assert_eq!(p.nemesis.as_ref().unwrap().strength, 55);
        assert_eq!(
            p.foe_move(900, FoeMove::TurnMan),
            Err(GameError::CannotSpend)
        );
        p.foe_move(900, FoeMove::HitMoney).unwrap();
        assert_eq!(p.hustle, 3);
        assert!(p.foe_options(900).iter().all(|o| o.wait > 0));
        let later = 900 + TURN_WEEKS * TICKS_PER_WEEK;
        assert!(p.foe_options(later).iter().all(|o| o.wait == 0));
        // Easier on Easy, harder on Hard.
        let at = |p: &mut Player, d| {
            p.difficulty = d;
            p.foe_fight_chance()
        };
        let (easy, hard) = (at(&mut p, Difficulty::Easy), at(&mut p, Difficulty::Hard));
        assert!(easy > hard);
        assert_eq!(corners().len(), 9);
    }

    #[test]
    fn an_older_save_gets_its_rival() {
        let mut w = starting_world(5).unwrap();
        w.join("player-save-0001", "Kid", "", "philly").unwrap();
        w.players[0].nemesis = None;
        w.upgrade();
        assert!(w.players[0].nemesis.is_some());
        assert!(w.players[0].events.is_empty());
    }
}
