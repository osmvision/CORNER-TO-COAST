//! Ending the day. Out of energy, the player can go home and sleep: the next morning the crew is
//! ready again. Nights are banked so nobody can spin the world alone: one more every four real
//! hours, three at most, and a new player starts with one.

use crate::player::{GameError, Player, tx};
use crate::{Entry, Tone};

/// Real hours (world ticks) between two banked nights.
pub const NIGHT_EVERY: u64 = 4;
/// Most nights a player can keep in reserve.
pub const NIGHTS_MAX: u8 = 3;

pub(crate) fn first_bank() -> u8 {
    1
}

impl Player {
    /// Called every world tick: a night is earned every `NIGHT_EVERY` ticks.
    pub(crate) fn bank_night(&mut self, tick: u64) {
        if tick.is_multiple_of(NIGHT_EVERY) {
            self.nights = (self.nights + 1).min(NIGHTS_MAX);
        }
    }

    /// Ticks until the next banked night, or 0 when the bank is full.
    pub fn next_night_in(&self, tick: u64) -> u64 {
        if self.nights >= NIGHTS_MAX {
            0
        } else {
            NIGHT_EVERY - tick % NIGHT_EVERY
        }
    }

    /// Go home and sleep: spends a banked night, refills energy, and the heat cools a little.
    pub fn end_day(&mut self, tick: u64) -> Result<Entry, GameError> {
        if self.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        if self.nights == 0 {
            return Err(GameError::NoNight);
        }
        self.nights -= 1;
        self.hustle = self.hustle.max(self.hustle_max());
        self.heat = self.heat.saturating_sub(3);
        let text = tx(
            "You call it a night. In the morning the crew is waiting on the stoop, coffee in hand, ready to go.",
            "Tu rentres dormir. Au matin, l'équipe t'attend sur le perron, café à la main, prête à repartir.",
        );
        let text = self.says(&text);
        self.note(tick, text, Tone::Good);
        Ok(self.ledger.last().cloned().expect("just written"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn awake() -> Player {
        let mut p = Player::new(
            "p-night-test".into(),
            "Rosa".into(),
            String::new(),
            "nyc".into(),
            0,
        );
        p.situation = None;
        p.nights = 1;
        p
    }

    #[test]
    fn ending_the_day_refills_energy_and_spends_a_night() {
        let mut p = awake();
        p.hustle = 0;
        p.end_day(10).unwrap();
        assert_eq!(p.hustle, p.hustle_max());
        assert_eq!(p.nights, 0);
        assert_eq!(p.end_day(11), Err(GameError::NoNight));
    }

    #[test]
    fn nights_bank_every_four_ticks_up_to_three() {
        let mut p = awake();
        p.nights = 0;
        for t in 1..=40 {
            p.bank_night(t);
        }
        assert_eq!(p.nights, NIGHTS_MAX);
        assert_eq!(p.next_night_in(41), 0);
        p.nights = 0;
        assert_eq!(p.next_night_in(41), 3);
    }
}
