//! The Back Room: a place that belongs to the gang. Everything in it is bought once, in order, does
//! one useful thing for good, and stays for whoever takes over (data/backroom.ron).

use std::sync::OnceLock;

use serde::Deserialize;

use crate::Difficulty;
use crate::hood::{Approach, Holder, SCOUT_BONUS, corners};
use crate::player::{Entry, GameError, PEffect, Player, Situation, Tone, tx};
use crate::world::{Text, World};

/// Cash a safe keeps out of everybody's reach.
const SAFE: i64 = 1000;
/// What the steel door keeps out of a raid's hands, in percent.
const DOOR: i64 = 33;
/// What the workbench adds to a load, in percent.
const FALSE_FLOOR: i64 = 10;
/// How far the jukebox takes the crew's loyalty, and a real home the player's nerves.
const LIKES_IT: u8 = 70;
const RESTED: u8 = 70;
/// What the bag adds to an attempt by force.
const HITS_HARDER: i64 = 4;
/// What the lawyer's desk and the doctor's corner leave of a bill, in percent.
const LAWYER_IN: i64 = 75;
const DOCTOR_IN: i64 = 50;
/// The respect the neon brings, every four weeks.
const NEON: i32 = 2;
/// How much more the neighbourhood loves whoever stopped the rents, as often.
const NO_RENT: i16 = 1;
const EVERY: u64 = 4;
/// What comes in every week: the Friday game, the bar, the dance floor.
const TAKES: [(&str, i64); 3] = [("cards", 50), ("bar", 100), ("club", 400)];

/// Something the gang can buy for its room.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Thing {
    pub id: String,
    /// Its place in the chain. Things with the same step exclude each other.
    pub step: u8,
    price: i64,
    pub name: Text,
    /// What it does for good, in one sentence.
    pub does: Text,
    /// What happened the day it came.
    pub told: Text,
    /// What somebody has to say about it, for as long as they are around.
    said: Option<(String, Text)>,
}

/// Something the story left behind, on the shelf.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Keepsake {
    pub id: String,
    flag: String,
    pub text: Text,
}

#[derive(Deserialize)]
struct Data {
    things: Vec<Thing>,
    keepsakes: Vec<Keepsake>,
    cards: Vec<Situation>,
}

fn data() -> &'static Data {
    static CATALOG: OnceLock<Data> = OnceLock::new();
    CATALOG.get_or_init(|| {
        ron::from_str(include_str!("../../../data/backroom.ron"))
            .expect("data/backroom.ron is valid")
    })
}

/// Everything there is to buy, in order.
pub fn things() -> &'static [Thing] {
    &data().things
}

/// The cards that exist only because of something in the room.
pub(crate) fn cards() -> &'static [Situation] {
    &data().cards
}

impl Thing {
    pub fn price(&self, difficulty: Difficulty) -> i64 {
        // One price for the whole life: a goal that runs away is no goal.
        let p = self.price * difficulty.prices() / 100;
        if p < 100 {
            (p + 4) / 5 * 5
        } else {
            p / 10 * 10
        }
    }

    /// "the couch", in the middle of a sentence.
    fn the(&self) -> Text {
        let (en, fr) = (&self.name.en, &self.name.fr);
        let en = match en.strip_prefix("A ") {
            Some(rest) => format!("the {rest}"),
            None => en[..1].to_lowercase() + &en[1..],
        };
        let fr = if let Some(rest) = fr.strip_prefix("Un ") {
            format!("le {rest}")
        } else if let Some(rest) = fr.strip_prefix("Une ") {
            format!("la {rest}")
        } else {
            fr[..1].to_lowercase() + &fr[1..]
        };
        // "le établi" is no French.
        let fr = match fr.split_once(' ') {
            Some(("le" | "la", rest)) if rest.starts_with(['a', 'e', 'é', 'i', 'o', 'u', 'h']) => {
                format!("l'{rest}")
            }
            _ => fr,
        };
        tx(en, fr)
    }
}

impl Player {
    /// It stands in the gang's room.
    pub fn owns(&self, thing: &str) -> bool {
        self.room.iter().any(|t| t == thing)
    }

    /// What can be bought next: one thing, or two to choose between. Empty once the room is whole.
    pub fn room_next(&self) -> Vec<&'static Thing> {
        let done = |step: u8| (things().iter()).any(|t| t.step == step && self.owns(&t.id));
        let next = (things().iter().map(|t| t.step)).find(|s| !done(*s));
        (things().iter()).filter(|t| Some(t.step) == next).collect()
    }

    /// What stands on the shelf.
    pub fn keepsakes(&self) -> Vec<&'static Keepsake> {
        (data().keepsakes.iter())
            .filter(|k| self.has_flag(&k.flag))
            .collect()
    }

    /// Who has something to say about it, and what: nobody who is dead, or still a stranger.
    pub fn room_word(&self, thing: &'static Thing) -> Option<(&'static str, &'static Text)> {
        let (who, text) = thing.said.as_ref()?;
        let gone = self.has_flag(&format!("{who}_dead"));
        let family = matches!(who.as_str(), "mom" | "robin") && !self.has_flag("heir");
        let here = (self.crew.iter()).any(|m| m.first_name().eq_ignore_ascii_case(who));
        (!gone && (family || here || self.knows(who))).then_some((who.as_str(), text))
    }

    /// Buys one thing for good. It costs cash and no energy.
    pub(crate) fn buy_thing(&mut self, tick: u64, id: &str) -> Result<Entry, GameError> {
        if self.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        let thing = (self.room_next().into_iter())
            .find(|t| t.id == id)
            .ok_or(GameError::CannotSpend)?;
        let cost = thing.price(self.difficulty);
        if self.cash < cost {
            return Err(GameError::CannotAfford);
        }
        self.cash -= cost;
        self.room.push(thing.id.clone());
        let (n, told) = (&thing.name, &thing.told);
        self.note(
            tick,
            tx(
                format!("{} for the back room: ${cost}. {}", n.en, told.en),
                format!("{} pour l'arrière-salle : {cost} $. {}", n.fr, told.fr),
            ),
            Tone::Good,
        );
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    /// What the room earns in a week. Nobody takes a cut: it is the crew's own place.
    pub(crate) fn room_take(&self) -> i64 {
        (TAKES.iter())
            .filter(|(t, _)| self.owns(t))
            .map(|(_, n)| n)
            .sum()
    }

    /// The end of a week in the room. Returns what it earned.
    pub(crate) fn room_week(&mut self, tick: u64) -> i64 {
        if self.room.is_empty() {
            return 0;
        }
        if self.owns("jukebox") {
            for m in self.crew.iter_mut().filter(|m| m.up()) {
                m.loyalty = m.loyalty.max((m.loyalty + 1).min(LIKES_IT));
            }
        }
        if self.owns("floor") && self.life.nerve < RESTED {
            self.life.nerve += 1;
        }
        if (tick / crate::TICKS_PER_WEEK).is_multiple_of(EVERY) {
            if self.owns("neon") {
                self.apply(tick, &[PEffect::Respect(NEON)]);
            }
            if self.owns("deed") {
                self.apply(tick, &[PEffect::Heart(NO_RENT)]);
            }
        }
        if self.owns("phone") {
            self.tip_off(tick);
        }
        let take = self.room_take();
        self.cash += take;
        take
    }

    /// The phone rings: the easiest corner left gets a little easier, once until somebody goes.
    fn tip_off(&mut self, tick: u64) {
        if self.gone.is_some() || self.in_prison() || self.life.regent.is_some() {
            return;
        }
        let open = |id: &str| self.holder(id) != Holder::You;
        if (self.hood.iter()).any(|s| s.scouted && open(&s.id)) {
            return;
        }
        let Some(c) = (corners().iter())
            .filter(|c| open(&c.id) && self.holder(&c.id) != Holder::Open)
            .min_by_key(|c| c.guard)
        else {
            return;
        };
        if let Some(s) = self.hood.iter_mut().find(|s| s.id == c.id) {
            s.scouted = true;
            s.tip = 0;
        }
        self.note(
            tick,
            tx(
                format!(
                    "The phone rang: somebody saw who watches {}, and when he sleeps. Next try +{SCOUT_BONUS}%.",
                    c.name.en
                ),
                format!(
                    "Le téléphone a sonné. {} : on sait qui surveille, et quand il dort. Prochain essai +{SCOUT_BONUS} %.",
                    c.name.fr
                ),
            ),
            Tone::Good,
        );
    }

    // ── What the things change elsewhere ──

    /// Cash nobody can reach.
    pub(crate) fn in_the_safe(&self) -> i64 {
        if self.owns("safe") { SAFE } else { 0 }
    }

    /// What a raid that takes this share of the money leaves with.
    pub(crate) fn seized(&self, percent: i64) -> i64 {
        let found = (self.cash - self.in_the_safe()).max(0) * percent / 100;
        if self.owns("door") {
            found * (100 - DOOR) / 100
        } else {
            found
        }
    }

    pub(crate) fn room_force(&self, approach: Approach) -> i64 {
        if approach == Approach::Force && self.owns("bag") {
            HITS_HARDER
        } else {
            0
        }
    }

    pub(crate) fn lawyer_bill(&self, bill: i64) -> i64 {
        self.bill("desk", LAWYER_IN, bill)
    }

    pub(crate) fn doctor_bill(&self, bill: i64) -> i64 {
        self.bill("bed", DOCTOR_IN, bill)
    }

    fn bill(&self, thing: &str, left: i64, bill: i64) -> i64 {
        if self.owns(thing) {
            bill * left / 100
        } else {
            bill
        }
    }

    /// What a truck holds, with and without its false floor.
    pub(crate) fn false_floor(&self, load: i64) -> i64 {
        if self.owns("bench") {
            load + load * FALSE_FLOOR / 100
        } else {
            load
        }
    }

    /// Something to do with the money while the crew settles in.
    pub(crate) fn room_goal(&self, weeks: u8) -> Option<Text> {
        let next = self.room_next();
        let price = next.first()?.price(self.difficulty);
        let the: Vec<Text> = next.iter().map(|t| t.the()).collect();
        let either =
            |or: &str, f: fn(&Text) -> &str| the.iter().map(f).collect::<Vec<_>>().join(or);
        let en = either(" or ", |t| &t.en);
        let fr = either(" ou ", |t| &t.fr);
        let (w_en, w_fr) = if weeks == 1 {
            ("1 more week".into(), "encore 1 semaine".into())
        } else {
            (
                format!("{weeks} more weeks"),
                format!("encore {weeks} semaines"),
            )
        };
        Some(if self.cash >= price {
            tx(
                format!("Your crew needs {w_en}. Meanwhile, buy {en} for the back room: ${price}."),
                format!(
                    "Il faut {w_fr} à ton équipe. En attendant, achète {fr} pour l'arrière-salle : {price} $."
                ),
            )
        } else {
            tx(
                format!("Your crew needs {w_en}. Meanwhile, save ${price} for {en}."),
                format!("Il faut {w_fr} à ton équipe. En attendant, garde {price} $ pour {fr}."),
            )
        })
    }
}

impl Player {
    /// The goal in the player's file is about the room: a tap on it goes there.
    pub fn room_is_goal(&self) -> bool {
        self.settling > 0 && self.room_goal(self.settling) == Some(self.goal())
    }
}

impl World {
    /// Buys the next thing for the gang's room.
    pub fn buy_thing(&mut self, id: &str, thing: &str) -> Result<Entry, GameError> {
        self.can_act(id, true)?;
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let entry = p.buy_thing(tick, thing)?;
        p.mark_seen(tick);
        Ok(entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CrewMember, Spend, TICKS_PER_WEEK, Trait};

    const ID: &str = "p-backroom-0001";

    fn world() -> World {
        let mut w = crate::starting_world(3).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Sam", "", &city).unwrap();
        let p = w.player_mut(ID).unwrap();
        p.situation = None;
        p.ensure_hood();
        w
    }

    fn me(w: &mut World) -> &mut Player {
        w.player_mut(ID).unwrap()
    }

    /// Buys up to and including this thing, whatever it costs.
    fn furnish(p: &mut Player, until: &str) {
        let last = things().iter().find(|t| t.id == until).unwrap().step;
        while let Some(t) = p.room_next().first().filter(|t| t.step <= last) {
            let id = if t.step == last { until } else { &t.id };
            let had = p.cash;
            p.cash = 1_000_000;
            p.buy_thing(0, id).unwrap();
            p.cash = had;
        }
    }

    #[test]
    fn the_chain_is_whole_and_only_ever_gets_dearer() {
        let all = things();
        assert_eq!(all.first().unwrap().price(Difficulty::Medium), 40);
        for (a, b) in all.iter().zip(&all[1..]) {
            assert!(b.step == a.step || b.step == a.step + 1, "{}", b.id);
            assert_eq!(b.step == a.step, b.price == a.price, "{}", b.id);
            assert!(b.price >= a.price, "{}", b.id);
        }
        for t in all {
            let [easy, medium, hard] = Difficulty::ALL.map(|d| t.price(d));
            assert!(easy < medium && medium < hard, "{}", t.id);
            for s in [&t.does, &t.told, &t.name] {
                assert!(!s.en.is_empty() && !s.fr.is_empty());
            }
        }
    }

    #[test]
    fn every_thing_can_be_reached_and_a_choice_closes_the_other_one() {
        for first in [true, false] {
            let mut w = world();
            let mut bought = 0;
            loop {
                let next = me(&mut w).room_next();
                let Some(t) = (if first { next.first() } else { next.last() }) else {
                    break;
                };
                me(&mut w).cash = t.price(Difficulty::Medium);
                w.buy_thing(ID, &t.id).unwrap();
                bought += 1;
                assert_eq!(me(&mut w).cash, 0, "{}", t.id);
                for other in next.iter().filter(|o| o.id != t.id) {
                    me(&mut w).cash = 1_000_000;
                    assert_eq!(w.buy_thing(ID, &other.id), Err(GameError::CannotSpend));
                }
            }
            assert_eq!(bought, things().last().unwrap().step);
        }
    }

    #[test]
    fn it_costs_its_price_and_no_energy() {
        let mut w = world();
        me(&mut w).cash = 39;
        assert_eq!(w.buy_thing(ID, "phone"), Err(GameError::CannotAfford));
        assert_eq!(w.buy_thing(ID, "couch"), Err(GameError::CannotSpend));
        assert_eq!(w.buy_thing(ID, "yacht"), Err(GameError::CannotSpend));
        me(&mut w).cash = 45;
        let energy = me(&mut w).hustle;
        w.buy_thing(ID, "phone").unwrap();
        assert_eq!((me(&mut w).cash, me(&mut w).hustle), (5, energy));
        assert_eq!(w.buy_thing(ID, "phone"), Err(GameError::CannotSpend));
    }

    #[test]
    fn nothing_is_bought_during_the_first_night() {
        let mut w = world();
        me(&mut w).situation = Some(crate::FIRST_NIGHT[0].into());
        me(&mut w).cash = 500;
        assert_eq!(w.buy_thing(ID, "phone"), Err(GameError::FirstNightFirst));
    }

    #[test]
    fn a_life_from_before_the_room_opens_with_an_empty_one() {
        let mut w = world();
        let new = ron::to_string(me(&mut w)).unwrap();
        let old = new.replace(",room:[]", "");
        assert_ne!(old, new);
        let p: Player = ron::from_str(&old).unwrap();
        assert!(p.room.is_empty());
        assert_eq!(p.room_next()[0].id, "phone");
    }

    #[test]
    fn the_safe_and_the_door_keep_money_from_a_raid() {
        let mut w = world();
        let p = me(&mut w);
        p.cash = 3000;
        let hides = p.stash_limit();
        assert_eq!(p.seized(40), 1200);
        furnish(p, "safe");
        assert_eq!(p.seized(40), 800);
        assert_eq!(p.stash_limit(), hides + 1000);
        furnish(p, "door");
        assert_eq!(p.seized(40), 536);
        p.cash = 900;
        assert_eq!(p.seized(40), 0);
    }

    #[test]
    fn the_phone_brings_one_tip_until_it_is_used() {
        let mut w = world();
        let p = me(&mut w);
        furnish(p, "phone");
        p.room_week(TICKS_PER_WEEK);
        let hot = |p: &Player| p.hood.iter().filter(|s| s.scouted).count();
        assert_eq!(hot(p), 1);
        p.room_week(2 * TICKS_PER_WEEK);
        assert_eq!(hot(p), 1);
    }

    #[test]
    fn the_couch_the_jukebox_and_the_floor_mend_people() {
        let mut w = world();
        let p = me(&mut w);
        let mut m = CrewMember::new("Ray", Trait::Loyal, 40);
        m.hurt = true;
        p.crew = vec![m];
        furnish(p, "couch");
        w.tick = TICKS_PER_WEEK;
        let beds = w.beds();
        w.crews_rest(&beds);
        let p = me(&mut w);
        assert_eq!((p.crew[0].hurt, p.crew[0].weak), (false, 2));
        furnish(p, "floor");
        p.life.nerve = 50;
        for week in 1..=60 {
            p.room_week(week * TICKS_PER_WEEK);
        }
        assert_eq!((p.crew[0].loyalty, p.life.nerve), (70, 70));
        p.crew[0].loyalty = 90;
        p.room_week(61 * TICKS_PER_WEEK);
        assert_eq!(p.crew[0].loyalty, 90, "it never takes loyalty away");
    }

    #[test]
    fn the_bag_the_radio_and_the_bench_help_a_little() {
        let mut w = world();
        let p = me(&mut w);
        let id = &corners()[0].id;
        let force = p.odds(id, Approach::Force).chance;
        let talk = p.odds(id, Approach::Talk).chance;
        furnish(p, "bag");
        assert_eq!(p.odds(id, Approach::Force).chance, force + 4);
        assert_eq!(p.odds(id, Approach::Talk).chance, talk);
        assert_eq!(p.false_floor(1000), 1100);
        let cooled = |room: &[&str]| {
            let mut w = world();
            let p = me(&mut w);
            p.heat = 60;
            p.room = room.iter().map(|s| (*s).into()).collect();
            p.tick(8, &mut crate::rng::Rng::for_tick(1, 1));
            p.heat
        };
        assert_eq!(cooled(&[]), cooled(&["radio"]) + 1);
    }

    #[test]
    fn the_desk_and_the_bed_cut_the_bills() {
        let bills = |room: &str| {
            let mut w = world();
            let p = me(&mut w);
            let mut m = CrewMember::new("Ray", Trait::Loyal, 40);
            m.hurt = true;
            m.away = 2;
            p.crew = vec![m];
            p.room = vec![room.into()];
            (
                p.bail_cost().unwrap(),
                p.spend_cost(Spend::Doctor, "").unwrap(),
            )
        };
        let (bail, doctor) = bills("");
        assert_eq!(bills("desk"), (bail * 75 / 100, doctor));
        assert_eq!(bills("bed"), (bail, doctor / 2));
    }

    #[test]
    fn the_cards_the_bar_and_the_club_pay_every_week() {
        let mut w = world();
        let p = me(&mut w);
        let net = p.weekly_net();
        p.room = ["cards", "bar", "club", "neon", "deed"]
            .map(String::from)
            .to_vec();
        let (respect, heart) = (p.respect, p.life.heart);
        assert_eq!(p.room_week(4 * TICKS_PER_WEEK), 550);
        assert_eq!(p.weekly_net(), net + 550);
        assert_eq!((p.respect, p.life.heart), (respect + 2, heart + 1));
        p.room_week(5 * TICKS_PER_WEEK);
        assert_eq!(p.respect, respect + 2);
    }

    #[test]
    fn a_card_waits_for_its_thing_and_every_thing_named_is_real() {
        let mut w = world();
        let t = w.tick;
        let p = me(&mut w);
        for s in cards() {
            let thing = s.requires[0].strip_prefix("room:").unwrap();
            assert!(things().iter().any(|t| t.id == thing), "{}", s.id);
            p.room.clear();
            p.life.stage = s.stages[0];
            assert!(!p.storylet_open(s, t), "{} without its {thing}", s.id);
            p.room = vec![thing.into()];
            assert!(p.storylet_open(s, t), "{} with its {thing}", s.id);
        }
        for (thing, _) in TAKES {
            assert!(things().iter().any(|t| t.id == thing));
        }
    }

    #[test]
    fn the_shelf_fills_from_the_story() {
        let mut w = world();
        let p = me(&mut w);
        p.flags.clear();
        assert!(p.keepsakes().is_empty());
        p.flags.push("dutch_fell".into());
        assert_eq!(p.keepsakes()[0].id, "key");
        let set = |f: &str| {
            crate::situations()
                .iter()
                .chain(crate::life_events())
                .flat_map(|s| &s.choices)
                .any(|c| c.flags.iter().any(|x| x == f))
        };
        for k in &data().keepsakes {
            assert!(set(&k.flag), "nothing ever sets {}", k.flag);
        }
    }

    #[test]
    fn while_the_crew_settles_the_goal_is_the_next_thing() {
        let mut w = world();
        let p = me(&mut w);
        furnish(p, "phone");
        p.settling = 3;
        p.cash = 20;
        let goal = p.goal();
        assert_eq!(
            goal.en,
            "Your crew needs 3 more weeks. Meanwhile, save $120 for the couch."
        );
        assert_eq!(
            goal.fr,
            "Il faut encore 3 semaines à ton équipe. En attendant, garde 120 $ pour le canapé."
        );
        p.cash = 500;
        assert!(p.goal().en.contains("buy the couch"));
        furnish(p, "safe");
        assert!(
            p.goal()
                .fr
                .contains("la radio de la police ou la porte blindée")
        );
        furnish(p, "door");
        assert!(p.goal().fr.contains("l'établi"), "{}", p.goal().fr);
        furnish(p, "deed");
        assert!(p.goal().en.contains("Collect"));
    }

    #[test]
    fn nobody_speaks_from_the_grave() {
        let mut w = world();
        let p = me(&mut w);
        let phone = &things()[0];
        p.flags.push("knows:pops".into());
        assert_eq!(p.room_word(phone).unwrap().0, "pops");
        p.flags.push("pops_dead".into());
        assert!(p.room_word(phone).is_none());
    }
}
