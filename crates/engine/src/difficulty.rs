//! How hard a life is, chosen when it starts and kept through its heirs. The story and the endings
//! are the same on all three; what moves is money, odds, and how hard the street hits back.

use serde::{Deserialize, Serialize};

use crate::player::{Player, Stage, tx};
use crate::street::Trade;
use crate::world::Text;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

    pub fn parse(s: &str) -> Option<Difficulty> {
        Difficulty::ALL.into_iter().find(|x| x.id() == s)
    }

    pub fn id(self) -> &'static str {
        self.of("easy", "medium", "hard")
    }

    pub fn name(self) -> Text {
        let (en, fr) = self.of(
            ("Easy", "Facile"),
            ("Medium", "Moyen"),
            ("Hard", "Difficile"),
        );
        tx(en, fr)
    }

    /// One plain sentence for the choice.
    pub fn line(self) -> Text {
        let (en, fr) = self.of(
            (
                "Corners pay more, prices are kinder, and trouble comes less often.",
                "Les coins rapportent plus, les prix sont plus doux et les ennuis plus rares.",
            ),
            (
                "The way the story was meant to be played.",
                "L'histoire comme elle a été pensée.",
            ),
            (
                "Less money, dearer help, and rivals who don't wait. Think first.",
                "Moins d'argent, une aide plus chère et des rivaux pressés. Réfléchis d'abord.",
            ),
        );
        tx(en, fr)
    }

    fn of<T>(self, easy: T, medium: T, hard: T) -> T {
        match self {
            Difficulty::Easy => easy,
            Difficulty::Medium => medium,
            Difficulty::Hard => hard,
        }
    }

    /// What a corner pays, in percent.
    pub(crate) fn income(self) -> i64 {
        self.of(125, 100, 80)
    }

    /// What help and turf cost, in percent.
    pub(crate) fn prices(self) -> i64 {
        self.of(75, 100, 130)
    }

    /// Added to the chance of taking a corner.
    pub(crate) fn odds(self) -> i64 {
        self.of(10, 0, -10)
    }

    /// How often the gang unit and the rivals come, in percent.
    pub(crate) fn trouble(self) -> i64 {
        self.of(60, 100, 200)
    }

    /// How long the crew needs to settle into a new corner, in percent.
    pub(crate) fn settling(self) -> i64 {
        self.of(70, 100, 130)
    }

    /// What a blow costs in health, in percent.
    pub(crate) fn harm(self) -> i64 {
        self.of(60, 100, 125)
    }

    /// Respect it takes, per corner held, for the rivals to leave you alone.
    pub(crate) fn respect_per_corner(self) -> i32 {
        self.of(8, 10, 14)
    }

    /// What a raid takes from the cash on hand, in percent: with a safehouse, and without.
    pub(crate) fn raid_takes(self) -> (i64, i64) {
        self.of((10, 25), (15, 40), (25, 55))
    }

    /// Added to the pace of every war, each week.
    pub(crate) fn war(self) -> i64 {
        self.of(3, 0, -2)
    }

    /// Weeks a city just won needs before the next war.
    pub(crate) fn city_settles(self) -> u64 {
        self.of(10, 17, 24)
    }

    /// How much cash the operation can hide, in percent.
    pub(crate) fn hiding(self) -> i64 {
        self.of(140, 100, 75)
    }
}

impl Player {
    /// A price as this player pays it today: help gets dearer with the size of the operation and
    /// the difficulty. Up to three corners it is the plain price.
    pub fn price(&self, base: i64) -> i64 {
        let past = (self.corners as i64 - FREE_CORNERS).max(0);
        let p = base * (100 + PRICE_STEP * past) / 100 * self.difficulty.prices() / 100;
        if p < 100 { p } else { p / 10 * 10 }
    }

    /// Percent of the weekly take the crew keeps. Nothing up to three corners; past that, everyone
    /// on the payroll wants a share, and so does every extra corner.
    pub fn crew_cut(&self) -> i64 {
        let past = (self.corners as i64 - FREE_CORNERS).max(0);
        if past == 0 {
            return 0;
        }
        (CUT_PER_HEAD * self.crew.len() as i64 + CUT_PER_CORNER * past).min(CUT_MOST)
    }

    /// What is left of the weekly take once the crew has had its cut.
    pub fn weekly_net(&self) -> i64 {
        let take = self.weekly_take();
        take - take * self.crew_cut() / 100
    }

    /// How much cash can be kept out of sight. Corners, fronts and a safehouse each hide more, and
    /// far more once the player is a boss, when everything worth buying costs that much too.
    pub fn stash_limit(&self) -> i64 {
        use crate::hood::{Holder, Upgrade};
        let built: i64 = (self.hood.iter())
            .filter(|s| s.holder == Holder::You)
            .map(|s| match s.upgrade {
                Some(Upgrade::Front) => HIDE_FRONT,
                Some(Upgrade::Safehouse) => HIDE_SAFEHOUSE,
                None => 0,
            })
            .sum();
        let size = HIDE_CORNER * self.corners as i64 + built;
        let known = match self.life.stage {
            Stage::Childhood | Stage::CornerKid | Stage::Crew => size * HIDE_SMALL_TIME / 100,
            Stage::Boss | Stage::Kingpin | Stage::LastChapter => size,
        };
        // A boss keeps a war chest.
        let chest = if self.empire_open() { HIDE_CHEST } else { 0 };
        let cities: i64 = self.empire.holds.iter().map(|h| h.income * 2).sum();
        let wash = self.trade(Trade::Wash) * HIDE_WASH;
        (HIDE_BASE + known + cities + chest + wash) * self.difficulty.hiding() / 100
    }

    /// What walks off at the end of a week: a quarter of what the operation cannot hide.
    pub(crate) fn walks_off(&self) -> i64 {
        (self.cash - self.stash_limit()).max(0) / 4
    }
}

/// Corners a player runs alone, before size starts to cost.
const FREE_CORNERS: i64 = 3;
/// Percent added to every price per corner past those.
const PRICE_STEP: i64 = 100;
const CUT_PER_HEAD: i64 = 4;
const CUT_PER_CORNER: i64 = 5;
const CUT_MOST: i64 = 65;
const HIDE_BASE: i64 = 2500;
const HIDE_CHEST: i64 = 6000;
/// A laundry front taken in another city.
const HIDE_WASH: i64 = 2500;
const HIDE_CORNER: i64 = 750;
const HIDE_FRONT: i64 = 1500;
const HIDE_SAFEHOUSE: i64 = 4000;
/// Percent of all that before the player is a boss.
const HIDE_SMALL_TIME: i64 = 15;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hood::{Approach, Holder, Upgrade};
    use crate::player::CrewMember;
    use crate::{Spend, Trait};

    fn boss(corners: usize, crew: usize) -> Player {
        let mut p = Player::new(
            "p-difficulty-01".into(),
            "Kid".into(),
            String::new(),
            "philly".into(),
            0,
        );
        p.ensure_hood();
        for s in p.hood.iter_mut().take(corners) {
            s.holder = Holder::You;
        }
        p.corners = corners as u32;
        p.crew = (0..crew)
            .map(|i| CrewMember {
                name: format!("N{i}"),
                trait_: Trait::Loyal,
                loyalty: 50,
                hurt: false,
            })
            .collect();
        p
    }

    #[test]
    fn a_small_operation_pays_plain_prices_and_no_cut() {
        for corners in 0..=3 {
            let p = boss(corners, 4);
            assert_eq!(p.crew_cut(), 0);
            assert_eq!(p.weekly_net(), p.weekly_take());
            assert_eq!(p.price(250), 250);
            assert_eq!(p.recruit_cost(), 60);
        }
    }

    #[test]
    fn a_big_operation_still_earns_more_but_pays_dearer() {
        for crew in [0, 4, 12] {
            for n in 3..9 {
                let (small, big) = (boss(n, crew), boss(n + 1, crew));
                assert!(big.price(250) > small.price(250));
                assert!(big.crew_cut() >= small.crew_cut());
                let gain = big.weekly_net() - small.weekly_net();
                assert!(gain < big.weekly_take() - small.weekly_take());
            }
        }
        assert!(boss(9, 4).weekly_net() > boss(4, 4).weekly_net());
        assert!(boss(9, 12).weekly_net() > boss(3, 4).weekly_net());
    }

    #[test]
    fn what_cannot_be_hidden_walks_and_a_front_hides_more() {
        let mut p = boss(3, 2);
        p.life.stage = Stage::Boss;
        let room = p.stash_limit();
        p.cash = room;
        assert_eq!(p.walks_off(), 0);
        p.cash = room + 400;
        assert_eq!(p.walks_off(), 100);
        p.hood[0].upgrade = Some(Upgrade::Front);
        assert_eq!(p.walks_off(), 0);
        let front = p.stash_limit();
        p.hood[1].upgrade = Some(Upgrade::Safehouse);
        assert!(front > room && p.stash_limit() > front);
        // The street hides less before the player is a boss.
        p.life.stage = Stage::Crew;
        assert!(p.stash_limit() < front);
    }

    #[test]
    fn the_three_modes_differ_the_way_they_say() {
        let [easy, medium, hard] = Difficulty::ALL.map(|d| {
            let mut p = boss(6, 3);
            p.difficulty = d;
            p.cash = 100_000;
            let odds = p.odds("overpass", Approach::Talk).chance;
            let front = p.spend_cost(Spend::Front, "stoop").unwrap();
            (p.weekly_net(), odds, front, p.stash_limit())
        });
        assert!(easy.0 > medium.0 && medium.0 > hard.0, "income");
        assert!(easy.1 > medium.1 && medium.1 >= hard.1, "odds");
        assert!(easy.2 < medium.2 && medium.2 < hard.2, "prices");
        assert!(easy.3 > medium.3 && medium.3 > hard.3, "room for cash");
        for d in Difficulty::ALL {
            assert_eq!(Difficulty::parse(d.id()), Some(d));
        }
    }
}
