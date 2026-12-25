use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::book::book_sets;
use crate::jobs::JobKind;
use crate::player::{Act, Entry, GameError, HUSTLE_MAX, Player, Tone, tx};
use crate::rng::{Rng, fnv};
use crate::world::Text;

/// Shift rewards grow for this many days in a row, then stay at the top.
pub const SHIFT_CAP: u32 = 7;
const SHIFT_CASH: [i64; SHIFT_CAP as usize] = [30, 40, 55, 70, 90, 115, 175];
const EVENTS_KEEP: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Perk {
    HustleMax,
    RecruitDiscount,
    CollectBonus,
    CrewRoom,
    CornerIncome,
    CoolHead,
    SharpEye,
    Shield,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Title {
    pub rep: u32,
    pub name: Text,
    pub perk: Option<Perk>,
    pub reward: Text,
}

/// Something worth celebrating, numbered so the client can tell which ones it already showed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub seq: u64,
    pub tick: u64,
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    LevelUp {
        level: u8,
        title: Text,
        reward: Text,
    },
    JobDone {
        job: Text,
        cash: i64,
        rep: u32,
        lucky: bool,
    },
    PageFound {
        page: u8,
        title: Text,
        teaser: Text,
    },
    SetComplete {
        set: u8,
        name: Text,
        bonus: Text,
    },
    BookComplete {
        rep: u32,
    },
    Shift {
        streak: u32,
        cash: i64,
        rep: u32,
        grace: bool,
    },
    /// An old choice comes back: its year, its words, and what it left behind.
    Echo {
        year: i32,
        /// A cast id, or empty for the narrator.
        who: String,
        choice: Text,
        text: Text,
        tone: Tone,
    },
    /// The rival speaks, or strikes.
    Rival {
        beat: crate::nemesis::RivalBeat,
        /// Their cast id: `foe`, the gang and the face.
        who: String,
        name: String,
        text: Text,
    },
    /// Something almost finished just was.
    GoalDone {
        name: Text,
        reward: Text,
        rep: u32,
    },
}

/// What claiming today's shift gives, or gave.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShiftPreview {
    pub ready: bool,
    pub streak: u32,
    /// The streak survived a missed day.
    pub grace: bool,
    pub cash: i64,
    pub rep: u32,
    /// Day seven and beyond: a shot at a Black Book page.
    pub page_chance: bool,
}

/// The player as they last saw themselves.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub tick: u64,
    pub cash: i64,
    pub corners: u32,
    pub crew: u32,
    pub rep: u32,
    pub respect: i32,
    pub heat: u8,
    pub noted: u64,
    pub event_seq: u64,
}

/// While you were away.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recap {
    pub since: u64,
    pub ticks: u64,
    pub cash: i64,
    pub corners: i64,
    pub crew: i64,
    pub rep: i64,
    pub respect: i64,
    pub heat: i64,
    pub entries: Vec<Entry>,
    pub events: Vec<Event>,
    pub situation_waiting: bool,
    pub hustle: u8,
    pub hustle_max: u8,
}

impl Recap {
    pub fn is_quiet(&self) -> bool {
        self.entries.is_empty() && self.events.is_empty() && self.cash == 0 && self.corners == 0
    }
}

pub fn titles() -> &'static [Title] {
    static TITLES: OnceLock<Vec<Title>> = OnceLock::new();
    TITLES.get_or_init(|| {
        ron::from_str(include_str!("../../../data/titles.ron")).expect("data/titles.ron is valid")
    })
}

pub fn title(level: usize) -> &'static Title {
    let all = titles();
    &all[level.min(all.len() - 1)]
}

pub fn level_for(rep: u32) -> usize {
    titles().iter().rposition(|t| rep >= t.rep).unwrap_or(0)
}

impl Player {
    pub fn level(&self) -> usize {
        level_for(self.rep)
    }

    pub fn title(&self) -> &'static Title {
        title(self.level())
    }

    /// None once the player is Kingpin.
    pub fn next_title(&self) -> Option<&'static Title> {
        titles().get(self.level() + 1)
    }

    /// How many times a perk was earned, from titles and completed Black Book sets.
    pub fn perks(&self, perk: Perk) -> u32 {
        let from_titles = titles()[..=self.level()]
            .iter()
            .filter(|t| t.perk == Some(perk))
            .count();
        let from_sets = book_sets()
            .iter()
            .enumerate()
            .filter(|(i, s)| s.perk == perk && self.has_set(*i as u8))
            .count();
        (from_titles + from_sets) as u32
    }

    pub fn hustle_max(&self) -> u8 {
        HUSTLE_MAX + self.perks(Perk::HustleMax) as u8
    }

    /// Cash for the handshake and a corner to feed the new mouth.
    pub fn can_recruit(&self) -> bool {
        self.crew.len() < self.crew_room() && self.cash >= self.recruit_cost()
    }

    pub fn recruit_cost(&self) -> i64 {
        let smooth = if self.identity.temperament == crate::Temperament::Smooth {
            15
        } else {
            0
        };
        // Past four mouths, everybody new asks for more.
        let more = 40 * (self.crew.len() as i64 - 4).max(0);
        let cost = (60 + more - smooth - 15 * self.perks(Perk::RecruitDiscount) as i64).max(30);
        self.sway("hire", self.price(cost))
    }

    pub fn crew_room(&self) -> usize {
        (2 + self.corners as usize * 2).min(12) + 2 * self.perks(Perk::CrewRoom) as usize
    }

    /// Per corner, per tick.
    /// Percent added to every corner's weekly take.
    pub fn take_bonus(&self) -> i64 {
        10 * self.perks(Perk::CornerIncome) as i64 + self.edge("rent", crate::powers::RENT)
    }

    /// Pressure from which the police can knock any week.
    pub fn raid_floor(&self) -> u8 {
        75 + 5 * self.perks(Perk::Shield) as u8
    }

    /// The player's own luck, apart from the world's dice so it never shifts anyone else's rolls.
    pub(crate) fn luck(&mut self) -> Rng {
        self.rolls += 1;
        Rng::for_tick(fnv(&self.id) ^ 0x4c55_434b ^ self.luck_seed, self.rolls)
    }

    pub(crate) fn event(&mut self, tick: u64, kind: EventKind) {
        self.event_seq += 1;
        self.events.push(Event {
            seq: self.event_seq,
            tick,
            kind,
        });
        if self.events.len() > EVENTS_KEEP {
            self.events.remove(0);
        }
    }

    /// Every new title refills hustle on top of its perk.
    pub(crate) fn gain_rep(&mut self, tick: u64, amount: u32) {
        let before = self.level();
        self.rep += amount;
        for level in before + 1..=self.level() {
            let t = title(level);
            self.hustle = self.hustle.max(self.hustle_max());
            self.note(
                tick,
                tx(
                    format!(
                        "Level {}: {}. {} Your energy is full again.",
                        level + 1,
                        t.name.en,
                        t.reward.en
                    ),
                    format!(
                        "Niveau {} : {}. {} Ton énergie est au maximum.",
                        level + 1,
                        t.name.fr,
                        t.reward.fr
                    ),
                ),
                Tone::Good,
            );
            self.event(
                tick,
                EventKind::LevelUp {
                    level: level as u8,
                    title: self.says(&t.name),
                    reward: t.reward.clone(),
                },
            );
        }
    }

    pub(crate) fn after_act(&mut self, tick: u64, act: Act, won: bool) {
        let rep = match act {
            Act::Dice => 3,
            Act::Collect => 4,
            Act::Recruit => 6,
            Act::TakeCorner if won => 15,
            Act::TakeCorner => 5,
            Act::LayLow => 2,
        };
        self.gain_rep(tick, rep);
        if act != Act::TakeCorner || won {
            self.count_job(act.into());
        }
        match act {
            Act::Dice => self.chance_page(tick, 20),
            Act::TakeCorner if won => self.chance_page(tick, 80),
            _ => false,
        };
        self.settle_jobs(tick);
    }

    pub(crate) fn after_choice(&mut self, tick: u64, on_the_street: bool) {
        self.gain_rep(tick, 10);
        if on_the_street {
            self.count_job(JobKind::Decide);
            self.chance_page(tick, 40);
        }
        self.settle_jobs(tick);
    }

    pub(crate) fn progress_tick(&mut self, tick: u64) {
        self.cool_tick();
        self.settle_jobs(tick);
        self.close_goals(tick, false);
    }

    pub fn shift_preview(&self, day: u32) -> ShiftPreview {
        let gap = day.saturating_sub(self.shift_day);
        let (streak, grace) = match gap {
            _ if self.shift_day == 0 => (1, false),
            0 => (self.streak, false),
            1 => (self.streak + 1, false),
            2 => (self.streak + 1, true),
            _ => (1, false),
        };
        let step = streak.clamp(1, SHIFT_CAP);
        ShiftPreview {
            ready: gap > 0,
            streak,
            grace,
            cash: SHIFT_CASH[step as usize - 1] * (4 + self.level() as i64) / 4,
            rep: 5 * step,
            page_chance: step == SHIFT_CAP,
        }
    }

    pub(crate) fn claim_shift(&mut self, tick: u64, day: u32) -> Result<ShiftPreview, GameError> {
        if self.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        let s = self.shift_preview(day);
        if !s.ready {
            return Err(GameError::AlreadyClaimed);
        }
        self.shift_day = day;
        self.streak = s.streak;
        self.best_streak = self.best_streak.max(s.streak);
        self.cash += s.cash;
        self.hustle = self.hustle_max();
        self.note(
            tick,
            tx(
                format!(
                    "On shift again (streak: {}). Pops slides ${} across the counter and the crew is ready to go.",
                    s.streak, s.cash
                ),
                format!(
                    "De service (série : {}). Pops fait glisser {} $ sur le comptoir et l'équipe est prête.",
                    s.streak, s.cash
                ),
            ),
            Tone::Good,
        );
        self.event(
            tick,
            EventKind::Shift {
                streak: s.streak,
                cash: s.cash,
                rep: s.rep,
                grace: s.grace,
            },
        );
        self.gain_rep(tick, s.rep);
        if s.page_chance {
            self.chance_page(tick, 350);
        }
        self.settle_jobs(tick);
        Ok(s)
    }

    pub(crate) fn mark_seen(&mut self, tick: u64) {
        self.foe_sees(tick);
        self.close_goals(tick, false);
        self.losses = 0;
        self.seen = Some(Snapshot {
            tick,
            cash: self.cash,
            corners: self.corners,
            crew: self.crew.len() as u32,
            rep: self.rep,
            respect: self.respect,
            heat: self.heat,
            noted: self.noted,
            event_seq: self.event_seq,
        });
    }

    pub fn recap(&self, now: u64) -> Recap {
        let mut recap = Recap {
            since: now,
            situation_waiting: self.situation.is_some(),
            hustle: self.hustle,
            hustle_max: self.hustle_max(),
            ..Recap::default()
        };
        let Some(s) = &self.seen else {
            return recap;
        };
        let fresh = (self.noted.saturating_sub(s.noted) as usize).min(self.ledger.len());
        recap.since = s.tick;
        recap.ticks = now.saturating_sub(s.tick);
        recap.cash = self.cash - s.cash;
        recap.corners = self.corners as i64 - s.corners as i64;
        recap.crew = self.crew.len() as i64 - s.crew as i64;
        recap.rep = self.rep as i64 - s.rep as i64;
        recap.respect = self.respect as i64 - s.respect as i64;
        recap.heat = self.heat as i64 - s.heat as i64;
        recap.entries = self.ledger[self.ledger.len() - fresh..].to_vec();
        recap.events = self
            .events
            .iter()
            .filter(|e| e.seq > s.event_seq)
            .cloned()
            .collect();
        recap
    }
}

#[cfg(test)]
pub(crate) fn street_player() -> Player {
    let mut p = Player::new(
        "player-test-0001".into(),
        "Kid".into(),
        String::new(),
        "philly".into(),
        0,
    );
    p.situation = None;
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level_ups(p: &Player) -> Vec<u8> {
        p.events
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::LevelUp { level, .. } => Some(level),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn titles_climb_from_lookout_to_kingpin() {
        let t = titles();
        assert_eq!(t.len(), 12);
        assert_eq!(t[0].rep, 0);
        let top = &t.last().unwrap().name.en;
        assert_eq!(crate::gendered(top, crate::Gender::Man), "Kingpin");
        assert_eq!(crate::gendered(top, crate::Gender::Woman), "Queenpin");
        assert!(t.windows(2).all(|w| w[0].rep < w[1].rep));
        assert!(
            t.iter()
                .all(|t| !t.name.fr.is_empty() && !t.reward.fr.is_empty())
        );
        assert!(t[1..].iter().all(|t| t.perk.is_some()));
    }

    #[test]
    fn level_up_lands_exactly_on_the_threshold() {
        let mut p = street_player();
        p.hustle = 0;
        p.gain_rep(3, titles()[1].rep - 1);
        assert_eq!(p.level(), 0);
        assert!(p.events.is_empty());
        p.gain_rep(4, 1);
        assert_eq!(p.level(), 1);
        assert_eq!(level_ups(&p), [1]);
        assert_eq!(p.hustle_max(), HUSTLE_MAX + 1);
        assert_eq!(p.hustle, p.hustle_max());
        assert_eq!(p.ledger.last().unwrap().tone, Tone::Good);
        assert_eq!(p.event_seq, 1);

        p.gain_rep(5, titles()[4].rep - p.rep);
        assert_eq!(level_ups(&p), [1, 2, 3, 4]);
        assert_eq!(p.title().name.en, "Block Captain");
        assert_eq!(p.next_title().unwrap().name.en, "Lieutenant");
        p.gain_rep(6, 1_000_000);
        assert_eq!(p.level(), titles().len() - 1);
        assert!(p.next_title().is_none());
        assert!(p.events.len() <= EVENTS_KEEP);
    }

    #[test]
    fn titles_grant_their_perks() {
        let mut p = street_player();
        p.corners = 1;
        assert_eq!(
            (p.recruit_cost(), p.crew_room(), p.take_bonus()),
            (60, 4, 0)
        );
        p.rep = titles()[2].rep;
        assert_eq!(p.recruit_cost(), 45);
        p.rep = titles()[4].rep;
        assert_eq!(p.crew_room(), 6);
        p.rep = titles()[6].rep;
        assert_eq!(p.take_bonus(), 10);
        p.rep = titles()[11].rep;
        assert_eq!(p.hustle_max(), HUSTLE_MAX + 4);
        assert_eq!(p.raid_floor(), 80);
    }

    #[test]
    fn shift_streak_grows_forgives_one_missed_day_and_caps() {
        let mut p = street_player();
        let s = p.claim_shift(1, 20_000).unwrap();
        assert_eq!((s.streak, s.grace), (1, false));
        assert_eq!(p.hustle, p.hustle_max());
        assert_eq!(
            p.claim_shift(1, 20_000).unwrap_err(),
            GameError::AlreadyClaimed
        );
        assert!(!p.shift_preview(20_000).ready);
        assert_eq!(p.claim_shift(2, 20_001).unwrap().streak, 2);
        let s = p.claim_shift(3, 20_003).unwrap();
        assert_eq!((s.streak, s.grace), (3, true));
        let cash = p.cash;
        let rep = p.rep;
        let s = p.claim_shift(4, 20_010).unwrap();
        assert_eq!(s.streak, 1);
        assert_eq!(p.best_streak, 3);
        assert!(
            p.cash > cash && p.rep > rep,
            "a long absence never costs anything"
        );
        assert!(p.events.iter().any(|e| matches!(
            e.kind,
            EventKind::Shift {
                streak: 3,
                grace: true,
                ..
            }
        )));
    }

    #[test]
    fn shift_rewards_climb_to_day_seven_then_hold() {
        let mut p = street_player();
        p.shift_day = 100;
        let cash: Vec<i64> = (0..10)
            .map(|streak| {
                p.streak = streak;
                p.shift_preview(101).cash
            })
            .collect();
        assert!(cash[..7].windows(2).all(|w| w[0] < w[1]));
        assert!(cash[6..].iter().all(|c| *c == cash[6]));
        p.streak = 6;
        assert!(p.shift_preview(101).page_chance);
        p.streak = 3;
        assert!(!p.shift_preview(101).page_chance);
    }

    #[test]
    fn no_shift_during_the_first_night() {
        let mut p = street_player();
        p.situation = Some("stash".into());
        assert_eq!(p.claim_shift(0, 1).unwrap_err(), GameError::FirstNightFirst);
    }

    #[test]
    fn recap_reports_what_happened_while_away() {
        let mut w = crate::starting_world(9).unwrap();
        let id = "player-test-0001";
        w.join(id, "Kid", "", "philly").unwrap();
        crate::opening::play_through(&mut w, id);
        let p = w.players.iter_mut().find(|p| p.id == id).unwrap();
        p.corners = 2;
        p.heat = 0;
        p.respect = 100;
        w.recap(id).unwrap();

        // A full week, so the corners pay their take.
        for _ in 0..crate::calendar::TICKS_PER_WEEK {
            w.tick();
        }
        let p = w.player(id).unwrap();
        let (cash, seen_cash, hustle) = (p.cash, p.seen.as_ref().unwrap().cash, p.hustle);
        let r = w.recap(id).unwrap();
        assert_eq!(r.ticks, crate::calendar::TICKS_PER_WEEK);
        assert_eq!(r.cash, cash - seen_cash);
        assert!(
            r.cash >= 90 + 120,
            "the stoop and Kim's Grocery paid their take"
        );
        assert_eq!(r.hustle, hustle);
        assert!(!r.is_quiet());

        let again = w.recap(id).unwrap();
        assert_eq!(again.ticks, 0);
        assert!(again.is_quiet());
    }

    #[test]
    fn recap_lists_only_new_entries_and_events() {
        let mut p = street_player();
        p.note(0, tx("old", "vieux"), Tone::Plain);
        p.mark_seen(0);
        p.gain_rep(1, titles()[1].rep);
        p.note(1, tx("new", "neuf"), Tone::Plain);
        let r = p.recap(5);
        assert_eq!((r.since, r.ticks, r.rep), (0, 5, titles()[1].rep as i64));
        assert_eq!(r.entries.len(), 2);
        assert_eq!(r.entries.last().unwrap().text.en, "new");
        assert_eq!(r.events.len(), 1);

        let mut never_seen = street_player();
        never_seen.cash = 900;
        assert!(never_seen.recap(50).is_quiet());
    }

    #[test]
    fn saves_from_before_progression_still_load() {
        let old = r#"(id: "player-test-0001", name: "Kid", nickname: "", city: "philly",
            cash: 40, heat: 5, respect: 0, standing: 0, hustle: 3, corners: 0, crew: [],
            flags: [], ledger: [], scheduled: [], situation: None, joined: 0,
            last_situation: 0, actions: 0)"#;
        let mut p: Player = ron::from_str(old).unwrap();
        assert_eq!(
            (p.rep, p.streak, p.jobs.len(), p.seen.clone()),
            (0, 0, 0, None)
        );
        assert_eq!(p.difficulty, crate::Difficulty::Medium);
        p.tick(1, &mut Rng::for_tick(1, 1));
        assert_eq!(p.jobs.len(), crate::JOB_SLOTS);
    }
}
