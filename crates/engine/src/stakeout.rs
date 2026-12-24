//! Asking around, played: the player hides across the street and watches a corner. What they
//! notice makes the next try there easier. On Auto it is `Spend::Scout`, a flat bonus.

use crate::hood::Spot;
use crate::money::Spend;
use crate::play::{Game, Opening, Played};
use crate::player::{Entry, GameError, Player, Tone, tx};
use crate::rng::fnv;
use crate::{SCOUT_BONUS, World, corner};

/// How much easier the next try is, by the number of things noticed.
const TIPS: [u8; 4] = [0, 8, 15, 20];

/// The corner a stakeout is about: "watch#kim".
pub fn parse_watch(target: &str) -> Option<&str> {
    target.strip_prefix("watch#")
}

impl Spot {
    /// What asking around is worth on the next try here.
    pub fn bonus(&self) -> i64 {
        match (self.scouted, self.tip) {
            (false, _) => 0,
            (true, 0) => SCOUT_BONUS,
            (true, tip) => i64::from(tip),
        }
    }
}

impl Player {
    fn stakeout_price(&self, id: &str) -> Result<i64, GameError> {
        let cost = (self.spend_cost(Spend::Scout, id)).ok_or(GameError::CannotSpend)?;
        if self.cash < cost {
            return Err(GameError::CannotAfford);
        }
        Ok(cost)
    }

    fn watched(&mut self, tick: u64, id: &str, found: u8) -> Result<Entry, GameError> {
        self.ensure_hood();
        let cost = self.stakeout_price(id)?;
        let name = &corner(id).ok_or(GameError::NoSuchCorner)?.name;
        let (en, fr) = (&name.en, &name.fr);
        let tip = TIPS[found.min(3) as usize];
        self.cash -= cost;
        self.actions += 1;
        if let Some(s) = self.hood.iter_mut().find(|s| s.id == id) {
            s.scouted = tip > 0;
            s.tip = tip;
        }
        let (text, tone) = match found {
            0 => (
                tx(
                    format!(
                        "A whole night across from {en}, and ${cost} in coffee and favours. You saw nothing."
                    ),
                    format!(
                        "{fr} : une nuit en face, {cost} $ de cafés et de services. Tu n'as rien vu."
                    ),
                ),
                Tone::Plain,
            ),
            1 | 2 => (
                tx(
                    format!("You watched {en} from the dark. You know part of it now: +{tip}%."),
                    format!(
                        "{fr} : tu as observé depuis l'ombre. Tu sais une partie de l'histoire : +{tip} %."
                    ),
                ),
                Tone::Good,
            ),
            _ => (
                tx(
                    format!(
                        "You know who stands on {en}, where the gun is, and when they sleep: +{tip}%."
                    ),
                    format!(
                        "{fr} : tu sais qui tient le coin, où est l'arme, et quand ils dorment : +{tip} %."
                    ),
                ),
                Tone::Good,
            ),
        };
        self.note(tick, text, tone);
        Ok(self.ledger.last().cloned().expect("just written"))
    }
}

impl World {
    /// Deals the stakeout. It costs money, never energy.
    pub(crate) fn watch_open(&self, id: &str, target: &str) -> Result<Option<Opening>, GameError> {
        self.can_act(id, true)?;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        p.stakeout_price(target)?;
        let (seed, _) = p.deal(self.seed ^ fnv(id), self.tick);
        Ok(Some(Opening {
            cost: 0,
            seed,
            game: Game::Watch {
                corner: target.to_owned(),
                held: p.holder(target),
            },
        }))
    }

    pub(crate) fn watch(
        &mut self,
        id: &str,
        target: &str,
        played: &Played,
    ) -> Result<Entry, GameError> {
        let opening = self.watch_open(id, target)?;
        if opening.is_none_or(|o| o.seed != played.seed) {
            return Err(GameError::StaleGame);
        }
        let tick = self.tick;
        let p = self.player_mut(id)?;
        let entry = p.watched(tick, target, played.found)?;
        p.mark_seen(tick);
        Ok(entry)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Act, Approach, Game, GameError, Outcome, Played, World, starting_world};

    const ME: &str = "p-watch-test";

    fn street() -> World {
        let mut w = starting_world(9).expect("data files are valid");
        let city = w.cities[0].id.clone();
        w.join(ME, "Rosa Vance", "", &city).expect("joins");
        let p = w.player_mut(ME).unwrap();
        p.situation = None;
        p.cash = 1_000;
        p.hustle = 6;
        w
    }

    fn deal(w: &World, target: &str, how: Approach) -> crate::Opening {
        (w.play_open(ME, Act::TakeCorner, target, how).unwrap()).expect("a game")
    }

    #[test]
    fn what_you_notice_helps_the_next_try_once() {
        for (found, bonus) in [(0, 0), (1, 8), (2, 15), (3, 20), (9, 20)] {
            let mut w = street();
            let talk = |w: &World| {
                w.player(ME)
                    .unwrap()
                    .odds("goldstar", Approach::Talk)
                    .chance as i64
            };
            let before = talk(&w);
            let o = deal(&w, "watch#goldstar", Approach::Force);
            assert!(matches!(o.game, Game::Watch { .. }) && o.cost == 0);
            let g = Played {
                seed: o.seed,
                found,
                ..Played::default()
            };
            w.play_act(ME, Act::TakeCorner, "watch#goldstar", Approach::Force, &g)
                .unwrap();
            let p = w.player(ME).unwrap();
            assert_eq!((p.cash, p.hustle), (960, 6));
            assert_eq!(talk(&w), before + bonus, "{found} found");
            // Played twice with one deal: refused. Nothing seen: the player may go again.
            let r = w.play_act(ME, Act::TakeCorner, "watch#goldstar", Approach::Force, &g);
            assert!(r.is_err());
            let again = w.play_open(ME, Act::TakeCorner, "watch#goldstar", Approach::Force);
            assert_eq!(again.is_ok(), found == 0);
        }
    }

    #[test]
    fn a_stakeout_needs_the_money_and_a_corner_that_is_not_yours() {
        let mut w = street();
        let open = |w: &World, t: &str| w.play_open(ME, Act::TakeCorner, t, Approach::Force);
        assert_eq!(open(&w, "watch#nowhere"), Err(GameError::CannotSpend));
        w.player_mut(ME).unwrap().cash = 10;
        assert_eq!(open(&w, "watch#kim"), Err(GameError::CannotAfford));
    }

    #[test]
    fn a_deal_costs_what_was_laid_on_the_table() {
        for (paid, percent) in [(0, 100), (70, 70), (3, 50), (140, 140), (255, 200)] {
            let mut w = street();
            let o = deal(&w, "kim", Approach::Pay);
            let Game::Haggle { price, cash, .. } = o.game else {
                panic!("not a deal: {:?}", o.game);
            };
            assert_eq!(cash, 1_000);
            let g = Played {
                seed: o.seed,
                outcome: Outcome::Won,
                paid,
                ..Played::default()
            };
            w.play_act(ME, Act::TakeCorner, "kim", Approach::Pay, &g)
                .unwrap();
            assert_eq!(w.player(ME).unwrap().cash, 1_000 - price * percent / 100);
        }
    }

    #[test]
    fn talking_is_its_own_game() {
        let w = street();
        let o = deal(&w, "kim", Approach::Talk);
        assert!(matches!(o.game, Game::Talk { .. }));
    }
}
