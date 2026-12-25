//! What money buys. Every spend names its target and changes a place, a person or a risk.
//!
//! Spending costs cash, never energy: money is the player's other way to act. Prices below are for a
//! small operation; `Player::price` raises them with its size.

use serde::{Deserialize, Serialize};

use crate::hood::{Holder, Upgrade, corner};
use crate::player::{Entry, GameError, PEffect, Player, ThreatKind, Tone, tx};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spend {
    /// Ask around about a corner the player doesn't hold: the next attempt there is easier.
    Scout,
    /// Open a legitimate front on a held corner: its weekly take is half again as much.
    Front,
    /// Keep a second stash on a held corner: a raid takes less and no corner.
    Safehouse,
    /// A lawyer kills a pending raid warrant.
    Lawyer,
    /// A doctor patches up the hurt crew.
    Doctor,
    /// Bail for everybody in a cell.
    Bail,
}

impl Spend {
    pub const ALL: [Spend; 6] = [
        Spend::Scout,
        Spend::Front,
        Spend::Safehouse,
        Spend::Lawyer,
        Spend::Doctor,
        Spend::Bail,
    ];

    pub fn parse(s: &str) -> Option<Spend> {
        Spend::ALL.into_iter().find(|x| format!("{x:?}") == s)
    }
}

pub const SCOUT_COST: i64 = 40;
pub const FRONT_COST: i64 = 250;
pub const SAFEHOUSE_COST: i64 = 200;
pub const LAWYER_COST: i64 = 200;
/// Per hurt crew member.
pub const DOCTOR_COST: i64 = 60;

impl Player {
    /// What a spend would cost now, or `None` when it makes no sense here (wrong corner, nothing to fix).
    pub fn spend_cost(&self, what: Spend, corner_id: &str) -> Option<i64> {
        let spot = self.spot(corner_id);
        let held = spot.is_some_and(|s| s.holder == Holder::You);
        match what {
            Spend::Scout => {
                (corner(corner_id).is_some() && !held && !spot.is_some_and(|s| s.scouted))
                    .then_some(self.price(SCOUT_COST))
            }
            Spend::Front | Spend::Safehouse => (held && spot.is_some_and(|s| s.upgrade.is_none()))
                .then_some(self.helped(if what == Spend::Front {
                    FRONT_COST
                } else {
                    SAFEHOUSE_COST
                })),
            Spend::Lawyer => self
                .threat
                .is_some_and(|t| t.kind == ThreatKind::Raid)
                .then_some(self.lawyer_bill(self.helped(LAWYER_COST))),
            Spend::Bail => self.bail_cost(),
            Spend::Doctor => {
                let hurt = self.crew.iter().filter(|m| m.hurt || m.weak > 0).count() as i64;
                let bills = hurt + self.life_hurt() as i64;
                (bills > 0).then_some(self.doctor_bill(bills * self.helped(DOCTOR_COST)))
            }
        }
    }

    /// The price of a doctor, a lawyer or a builder.
    fn helped(&self, base: i64) -> i64 {
        self.sway("favours", self.price(base))
    }

    /// The player needs a doctor too.
    fn life_hurt(&self) -> bool {
        self.life.health < 60
    }

    pub fn spend(&mut self, tick: u64, what: Spend, corner_id: &str) -> Result<Entry, GameError> {
        self.ensure_hood();
        let cost = self
            .spend_cost(what, corner_id)
            .ok_or(GameError::CannotSpend)?;
        if self.cash < cost {
            return Err(GameError::CannotAfford);
        }
        self.cash -= cost;
        let name = corner(corner_id).map(|c| c.name.clone());
        let (en, fr) = name.as_ref().map_or((String::new(), String::new()), |n| {
            (n.en.clone(), n.fr.clone())
        });
        let text = match what {
            Spend::Scout => {
                if let Some(s) = self.hood.iter_mut().find(|s| s.id == corner_id) {
                    s.scouted = true;
                }
                tx(
                    format!(
                        "${cost} in the right pockets. You know who stands on {en}, and when they sleep."
                    ),
                    format!(
                        "{fr} : {cost} $ dans les bonnes poches. Tu sais qui tient le coin, et quand ils dorment."
                    ),
                )
            }
            Spend::Front | Spend::Safehouse => {
                let up = if what == Spend::Front {
                    Upgrade::Front
                } else {
                    Upgrade::Safehouse
                };
                let room = self.stash_limit();
                if let Some(s) = self.hood.iter_mut().find(|s| s.id == corner_id) {
                    s.upgrade = Some(up);
                }
                let room = self.stash_limit() - room;
                if up == Upgrade::Front {
                    let take = self.take_of(corner_id);
                    tx(
                        format!(
                            "{en} gets a front: a counter, a sign, a set of books. It pays ${take} a week now, and hides ${room} more."
                        ),
                        format!(
                            "{fr} : une façade, un comptoir, une enseigne, des livres de comptes. Ça rapporte {take} $ par semaine maintenant, et ça cache {room} $ de plus."
                        ),
                    )
                } else {
                    tx(
                        format!(
                            "A back room near {en}, a new lock, and only two keys. If the gang unit comes, they find the wrong door. It hides ${room} more."
                        ),
                        format!(
                            "{fr} : une arrière-salle, une serrure neuve et seulement deux clés. Si la brigade vient, elle trouvera la mauvaise porte. Ça cache {room} $ de plus."
                        ),
                    )
                }
            }
            Spend::Lawyer => {
                self.threat = None;
                self.apply(tick, &[PEffect::Heat(-10), PEffect::Law(2)]);
                tx(
                    format!(
                        "${cost} for Sol Brenner, attorney at law. By lunch the warrant has a typo and a judge who hates typos."
                    ),
                    format!(
                        "{cost} $ pour Sol Brenner, avocat. À midi, le mandat a une faute de frappe et un juge qui déteste les fautes de frappe."
                    ),
                )
            }
            Spend::Bail => self.pay_bail(cost),
            Spend::Doctor => {
                for m in self.crew.iter_mut().filter(|m| m.hurt || m.weak > 0) {
                    if m.hurt {
                        m.loyalty = (m.loyalty + 10).min(100);
                    }
                    m.hurt = false;
                    m.weak = 0;
                }
                if self.life_hurt() {
                    self.apply(tick, &[PEffect::Health(30)]);
                }
                tx(
                    format!(
                        "Doc Abernathy comes up the back stairs with his bag. ${cost}, no questions, and everyone is on their feet."
                    ),
                    format!(
                        "Doc Abernathy monte par l'escalier de service avec sa sacoche. {cost} $, pas de questions, et tout le monde est sur pied."
                    ),
                )
            }
        };
        self.note(tick, text, Tone::Good);
        Ok(self.ledger.last().cloned().expect("just written"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hood::Approach;
    use crate::player::{CrewMember, Threat, Trait};
    use crate::rng::Rng;

    fn street() -> Player {
        let mut p = Player::new(
            "player-money-001".into(),
            "Kid".into(),
            String::new(),
            "philly".into(),
            0,
        );
        p.situation = None;
        p.cash = 2000;
        p.hustle = 7;
        p.ensure_hood();
        p
    }

    #[test]
    fn asking_around_makes_the_next_try_easier_once() {
        let mut p = street();
        let before = p.odds("goldstar", Approach::Talk).chance;
        p.spend(1, Spend::Scout, "goldstar").unwrap();
        assert_eq!(p.odds("goldstar", Approach::Talk).chance, before + 15);
        assert_eq!(p.spend_cost(Spend::Scout, "goldstar"), None);
        let mut rng = Rng::for_tick(2, 2);
        let _ = p.take(2, &mut rng, "goldstar", Approach::Talk);
        assert!(!p.spot("goldstar").unwrap().scouted);
    }

    #[test]
    fn a_front_raises_the_take_and_goes_with_the_corner() {
        let mut p = street();
        let mut rng = Rng::for_tick(3, 3);
        while p.holder("kim") != Holder::You {
            p.hustle = 7;
            p.take(1, &mut rng, "kim", Approach::Pay).unwrap();
        }
        assert_eq!(p.weekly_take(), 120);
        assert_eq!(p.spend_cost(Spend::Front, "goldstar"), None, "not held");
        p.spend(2, Spend::Front, "kim").unwrap();
        assert_eq!(p.weekly_take(), 180);
        assert_eq!(
            p.spend_cost(Spend::Safehouse, "kim"),
            None,
            "one building per corner"
        );
        p.lose_corner(None);
        assert_eq!(p.spot("kim").unwrap().upgrade, None);
        assert_eq!(p.weekly_take(), 0);
    }

    #[test]
    fn a_lawyer_kills_a_raid_and_a_doctor_heals() {
        let mut p = street();
        assert_eq!(p.spend(1, Spend::Lawyer, ""), Err(GameError::CannotSpend));
        p.threat = Some(Threat {
            kind: ThreatKind::Raid,
            due: 9,
        });
        p.spend(1, Spend::Lawyer, "").unwrap();
        assert!(p.threat.is_none());
        p.crew.push(CrewMember {
            hurt: true,
            ..CrewMember::new("Tommy", Trait::Muscle, 40)
        });
        assert_eq!(p.spend_cost(Spend::Doctor, ""), Some(DOCTOR_COST));
        p.cash = 10;
        assert_eq!(p.spend(1, Spend::Doctor, ""), Err(GameError::CannotAfford));
        p.cash = 100;
        p.spend(1, Spend::Doctor, "").unwrap();
        assert!(!p.crew[0].hurt);
    }
}
