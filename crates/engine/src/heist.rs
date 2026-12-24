//! Robbing a place by hand: the player is inside, fills a bag, and has to be out before the alarm.
//! The page plays it (public/js/play/heist.js); this file says what the bag is worth.

use serde::{Deserialize, Serialize};

use crate::play::{Mate, Played};
use crate::player::{Player, tx};
use crate::street::Trade;
use crate::world::Text;

/// The most a bag holds, in percent of an average robbery on Auto that goes well.
const BAG_MOST: i64 = 160;
/// Whoever is caught keeps what fits in a pocket: this much of the bag, in percent.
const POCKET: i64 = 12;
/// Heat by how awake the place was when the player walked out: asleep, stirring, up, at the bell.
const HEAT: [i16; 4] = [5, 7, 9, 11];
/// From here a robbery hurts the gang, and the street hears about it.
const REAL: i64 = 40;

/// What the page needs to know to deal a robbery.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub spot: String,
    pub trade: Trade,
    /// The camera on the wall is the one of the year.
    pub year: i32,
    /// The same odds as Auto: they set how long the place stays asleep.
    pub odds: u8,
    /// Dollars for a bag of 100.
    pub take: i64,
    pub crew: Vec<Mate>,
}

/// How a robbery ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Haul {
    /// Walked back out with an empty bag.
    Nothing,
    Out {
        loot: i64,
        heat: i16,
        respect: i32,
        /// Big enough to weaken the gang in this city.
        real: bool,
    },
    Caught {
        pocket: i64,
    },
}

/// The middle of what Auto brings in, in dollars.
pub(crate) fn average(loot: (i64, i64)) -> i64 {
    (loot.0 + loot.1) / 2
}

/// What the bag is worth. Everything the page says is clamped here.
pub(crate) fn judge(played: &Played, loot: (i64, i64)) -> Haul {
    let bag = i64::from(played.bag).min(BAG_MOST);
    let worth = average(loot) * bag / 100;
    if played.caught {
        return Haul::Caught {
            pocket: worth * POCKET / 100 / 10 * 10,
        };
    }
    if worth == 0 {
        return Haul::Nothing;
    }
    Haul::Out {
        loot: worth,
        heat: HEAT[played.seen.min(3) as usize],
        respect: if bag >= REAL { 3 } else { 0 },
        real: bag >= REAL,
    }
}

/// The line of the Ledger for a bag that made it out.
pub(crate) fn line(name: &Text, loot: i64, usual: i64) -> Text {
    if loot * 100 < usual * REAL {
        tx(
            format!(
                "{}: you take what is near the door and go. ${loot}. Small, but nobody bled for it.",
                name.en
            ),
            format!(
                "{} : tu prends ce qui traîne près de la porte et tu files. {loot} $. Peu, mais personne n'a saigné.",
                name.fr
            ),
        )
    } else if loot * 100 >= usual * 130 {
        tx(
            format!(
                "{}: you left them the walls. ${loot}, and one gang that wants a name.",
                name.en
            ),
            format!(
                "{} : tu ne leur as laissé que les murs. {loot} $, et un gang qui cherche un nom.",
                name.fr
            ),
        )
    } else {
        tx(
            format!(
                "{}: in and out in four minutes. ${loot}, and one gang that wants a name.",
                name.en
            ),
            format!(
                "{} : quatre minutes, montre en main. {loot} $, et un gang qui cherche un nom.",
                name.fr
            ),
        )
    }
}

impl Player {
    /// The alarm fell with the player inside: what is left, and why.
    pub(crate) fn note_caught(&mut self, name: &Text, pocket: i64) {
        self.cash += pocket;
        let Some(e) = self.ledger.last_mut() else {
            return;
        };
        // The end of the line may already say who got hurt.
        let hurt = |s: &str, stop: &str| s.split_once(stop).map_or("", |(_, r)| r).to_owned();
        let (en, fr) = (hurt(&e.text.en, "bleeding."), hurt(&e.text.fr, "en sang."));
        let kept = if pocket > 0 {
            (
                format!(" ${pocket} left in your pockets."),
                format!(" Il te reste {pocket} $ au fond des poches."),
            )
        } else {
            (String::new(), String::new())
        };
        e.text = tx(
            format!(
                "{}: one minute too long. The alarm, then four men. The bag stays there and you leave bleeding.{}{en}",
                name.en, kept.0
            ),
            format!(
                "{} : une minute de trop. L'alarme, puis quatre hommes. Le sac reste là-bas et tu ressors en sang.{}{fr}",
                name.fr, kept.1
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hood::Approach;
    use crate::player::{CrewMember, Stage, Tone, Trait};
    use crate::rng::Rng;
    use crate::world::World;
    use crate::{Act, Game, Outcome};

    const ID: &str = "p-heist-01";
    const SPOT: &str = "cleveland#0";

    fn kid() -> World {
        let mut w = crate::starting_world(5).unwrap();
        w.join(ID, "Rosa Vance", "", "cleveland").unwrap();
        let p = &mut w.players[0];
        p.situation = None;
        p.life.stage = Stage::CornerKid;
        p.hustle = 6;
        p.cash = 500;
        p.crew = vec![CrewMember {
            name: "Ox".into(),
            trait_: Trait::Muscle,
            loyalty: 70,
            hurt: false,
        }];
        w
    }

    fn job(w: &World) -> (u32, Job) {
        let o = w.play_open(ID, Act::TakeCorner, SPOT, Approach::Force);
        let o = o.unwrap().unwrap();
        assert_eq!(o.cost, crate::HIT_COST);
        match o.game {
            Game::Heist(job) => (o.seed, job),
            g => panic!("{g:?}"),
        }
    }

    /// Plays one robbery in a new life: the world after it, and the job.
    fn rob(bag: u8, seen: u8, caught: bool) -> (World, Job) {
        let mut w = kid();
        let (seed, job) = job(&w);
        let played = Played {
            seed,
            bag,
            seen,
            caught,
            // What a standoff would have said means nothing here.
            outcome: Outcome::Won,
            edge: 3,
            ..Played::default()
        };
        w.play_act(ID, Act::TakeCorner, SPOT, Approach::Force, &played)
            .unwrap();
        (w, job)
    }

    #[test]
    fn the_bag_pays_what_is_in_it_and_never_more_than_its_size() {
        let (w, job) = rob(100, 1, false);
        assert_eq!(w.players[0].cash, 500 + job.take);
        assert_eq!(w.players[0].hustle, 6 - crate::HIT_COST);
        let (w, _) = rob(255, 0, false);
        assert_eq!(w.players[0].cash, 500 + job.take * 160 / 100);
        // Robbed is robbed: the place is closed for a while.
        let odds = (w.table()).street_odds(&w.players[0], SPOT, Approach::Force);
        assert!(odds.unwrap().block.is_some());
    }

    #[test]
    fn a_loud_robbery_is_a_hotter_one() {
        let heat: Vec<u8> = [0, 1, 2, 3, 200]
            .map(|seen| rob(80, seen, false).0.players[0].heat)
            .to_vec();
        assert!(heat[0] < heat[1] && heat[1] < heat[2] && heat[2] < heat[3]);
        assert_eq!(heat[3], heat[4]);
    }

    #[test]
    fn caught_inside_costs_the_bag_and_blood() {
        let was = kid().players[0].clone();
        let (w, job) = rob(255, 3, true);
        let p = &w.players[0];
        assert!((500..=500 + job.take / 5).contains(&p.cash));
        assert!(p.heat > was.heat && p.life.health < was.life.health && p.respect < was.respect);
        let last = p.ledger.last().unwrap();
        assert_eq!(last.tone, Tone::Bad);
        assert!(last.text.en.contains("The alarm") && last.text.fr.contains("L'alarme"));
        assert!(p.empire.soft.is_empty());
    }

    #[test]
    fn a_handful_of_change_earns_no_name() {
        let was = kid().players[0].clone();
        let (w, job) = rob(10, 0, false);
        let p = &w.players[0];
        assert_eq!((p.cash, p.respect), (500 + job.take / 10, was.respect));
        assert!(p.empire.soft.is_empty());
        let (w, _) = rob(0, 0, false);
        let p = &w.players[0];
        assert_eq!(
            (p.cash, p.heat, p.respect),
            (500, was.heat, was.respect - 1)
        );
        assert!(p.empire.robbed.is_empty());
    }

    /// The bags of simulated robbers, measured on heist.js over all eight trades (four ways to
    /// decide when to leave, 700 robberies each):
    /// what a decent player brings home by the odds, everything lost included.
    const DECENT: [(i64, i64); 3] = [(55, 71), (70, 87), (88, 105)];

    #[test]
    fn decent_hands_bring_home_about_what_auto_does() {
        let (_, job) = rob(100, 0, false);
        let mut rng = Rng::for_tick(9, 9);
        let mid = |lo: i64, hi: i64, rng: &mut Rng| {
            (0..4_000).map(|_| rng.range(lo, hi)).sum::<i64>() / 4_000
        };
        let w = kid();
        let odds = (w.table()).street_odds(&w.players[0], SPOT, Approach::Force);
        let (lo, hi) = odds.unwrap().loot;
        assert!((mid(lo, hi, &mut rng) - job.take).abs() <= job.take / 20 + 1);
        for (chance, bag) in DECENT {
            assert!((chance..=chance * 135 / 100).contains(&bag), "{chance}");
        }
    }

    #[test]
    fn a_result_only_fits_its_own_robbery() {
        let mut w = kid();
        let played = Played {
            seed: job(&w).0 ^ 1,
            bag: 100,
            ..Played::default()
        };
        let before = w.players[0].clone();
        let r = w.play_act(ID, Act::TakeCorner, SPOT, Approach::Force, &played);
        assert_eq!(r, Err(crate::GameError::StaleGame));
        assert_eq!(before, w.players[0]);
    }
}
