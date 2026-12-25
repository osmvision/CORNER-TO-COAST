//! How far the player's name has travelled: the map opens by itself on that much of the country.
//! It never goes back, so a lost corner does not close what was opened.

use serde::{Deserialize, Serialize};

use crate::hood::corner;
use crate::player::{Player, Stage, tx};
use crate::world::Text;

/// What the map opens on, from the closest to the widest.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Reach {
    /// Their own few streets.
    #[default]
    Streets,
    City,
    /// The cities around theirs.
    Region,
    Country,
}

/// Corners taken, all in all, before people across town know the name.
const TOWN_CORNERS: usize = 4;

impl Reach {
    /// Why the map just opened up. Nothing for the streets: that is where everybody starts.
    pub fn why(self) -> Option<Text> {
        Some(match self {
            Reach::Streets => return None,
            Reach::City => tx(
                "People across town know your name now. The city opens up.",
                "À l'autre bout de la ville, on connaît ton nom. La ville s'ouvre à toi.",
            ),
            Reach::Region => tx(
                "They talk about you on the highway. The next cities are within reach.",
                "On parle de toi jusque sur l'autoroute. Les villes d'à côté sont à ta portée.",
            ),
            Reach::Country => tx(
                "You are on the map now, coast to coast. The whole country is open.",
                "Tu es sur la carte, d'une côte à l'autre. Tout le pays est ouvert.",
            ),
        })
    }
}

impl Player {
    /// Corners taken at least once, whoever holds them today.
    fn corners_ever(&self) -> usize {
        self.flags
            .iter()
            .filter_map(|f| f.strip_prefix("took:"))
            .filter(|id| corner(id).is_some())
            .count()
    }

    pub fn reach(&self) -> Reach {
        let stage = self.life.stage;
        if stage >= Stage::Kingpin || !self.empire.holds.is_empty() {
            Reach::Country
        } else if stage >= Stage::Boss {
            Reach::Region
        } else if stage >= Stage::Crew || self.corners_ever().max(self.owned()) >= TOWN_CORNERS {
            Reach::City
        } else {
            Reach::Streets
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hood::{Holder, corners};

    fn kid() -> Player {
        let mut p = Player::new(
            "player-reach-0001".into(),
            "Kid".into(),
            String::new(),
            "philly".into(),
            0,
        );
        p.ensure_hood();
        p
    }

    #[test]
    fn a_new_life_sees_its_own_streets() {
        assert_eq!(kid().reach(), Reach::Streets);
        assert_eq!(Reach::Streets.why(), None);
    }

    #[test]
    fn the_city_opens_with_the_fourth_corner_and_stays_open() {
        let mut p = kid();
        for (n, c) in corners().iter().take(TOWN_CORNERS).enumerate() {
            assert_eq!(p.reach(), Reach::Streets, "{n} corners");
            p.hood
                .iter_mut()
                .find(|s| s.id == c.id)
                .expect("filled in")
                .holder = Holder::You;
            // As `take` writes them: once for the corner, once for the way it was taken.
            p.flags.push(format!("took:{}", c.id));
            p.flags.push(format!("took:{}:Force", c.id));
        }
        assert_eq!(p.reach(), Reach::City);
        p.lose_corner(None);
        assert_eq!(p.reach(), Reach::City);
    }

    #[test]
    fn each_stage_opens_the_map_further() {
        let mut p = kid();
        let mut last = Reach::Streets;
        for (stage, reach) in [
            (Stage::CornerKid, Reach::Streets),
            (Stage::Crew, Reach::City),
            (Stage::Boss, Reach::Region),
            (Stage::Kingpin, Reach::Country),
            (Stage::LastChapter, Reach::Country),
        ] {
            p.life.stage = stage;
            assert_eq!(p.reach(), reach, "{stage:?}");
            assert!(p.reach() >= last);
            last = reach;
        }
    }
}
