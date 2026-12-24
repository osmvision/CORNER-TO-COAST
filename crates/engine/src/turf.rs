use serde::{Deserialize, Serialize};

use crate::player::{Tone, tx};
use crate::rng::Rng;
use crate::world::{City, Personality, World};

/// Ticks between a move being announced and it landing.
pub const WARNING_TICKS: u64 = 3;
const MAX_PENDING: usize = 2;
const NEWS_KEEP: usize = 200;
const NEIGHBOURS: usize = 3;

/// A power's announced move on a city, visible on the map until it lands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intent {
    pub power: String,
    pub from: String,
    pub city: String,
    pub due: u64,
    pub stake: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum News {
    Takeover {
        city: String,
        from: String,
        to: String,
    },
    Repelled {
        city: String,
        by: String,
        attacker: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldEvent {
    pub tick: u64,
    pub news: News,
}

/// Chance per mille, each tick, that a power starts a move.
fn appetite(p: Personality) -> i64 {
    use Personality::*;
    match p {
        Expansionist => 30,
        Flashy | Chaotic => 25,
        Opportunist => 22,
        Schemer => 16,
        TollKeeper => 14,
        Merchant => 10,
        Diplomat | Patient | Banker => 8,
        Paranoid | Defensive | Isolationist => 5,
    }
}

fn distance(a: &City, b: &City) -> f64 {
    let dx = (a.lon - b.lon) * ((a.lat + b.lat) / 2.0).to_radians().cos();
    let dy = a.lat - b.lat;
    dx * dx + dy * dy
}

impl World {
    /// The few cities closest to `city`: where a power can reach from there.
    pub fn neighbours(&self, city: &str) -> Vec<&City> {
        let Some(c) = self.cities.iter().find(|c| c.id == city) else {
            return Vec::new();
        };
        let mut rest: Vec<&City> = self.cities.iter().filter(|o| o.id != c.id).collect();
        rest.sort_by(|a, b| {
            distance(c, a)
                .total_cmp(&distance(c, b))
                .then(a.id.cmp(&b.id))
        });
        rest.truncate(NEIGHBOURS);
        rest
    }

    fn defence(&self, city: &City) -> i64 {
        let owner = self.power(&city.owner);
        let home = owner.is_some_and(|p| p.home_states.contains(&city.state));
        let chest = owner.map_or(0, |p| p.cash.max(0) / 10);
        let last_stand = self.held(&city.owner) <= 2;
        city.income * (1 + home as i64 + last_stand as i64) + chest
    }

    fn held(&self, power: &str) -> i64 {
        self.cities.iter().filter(|c| c.owner == power).count() as i64
    }

    pub(crate) fn resolve_moves(&mut self, now: u64, rng: &mut Rng) -> Vec<WorldEvent> {
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.intents)
            .into_iter()
            .partition(|i| i.due <= now);
        self.intents = later;

        let mut out = Vec::new();
        for intent in due {
            let Some(ci) = self.cities.iter().position(|c| c.id == intent.city) else {
                continue;
            };
            let defender = self.cities[ci].owner.clone();
            if defender == intent.power {
                continue;
            }
            if defender == crate::YOU {
                self.defend(&intent, rng);
                continue;
            }
            let city = &self.cities[ci];
            let def = self.defence(city);
            let att = intent.stake * 4 / (4 + self.held(&intent.power));
            let odds = (100 * att / (att + def).max(1)).clamp(10, 85) - city.heat as i64 / 5;
            let news = if rng.range(1, 100) <= odds {
                let c = &mut self.cities[ci];
                c.owner = intent.power.clone();
                c.heat = c.heat.saturating_add(15).min(100);
                News::Takeover {
                    city: intent.city.clone(),
                    from: defender,
                    to: intent.power.clone(),
                }
            } else {
                let c = &mut self.cities[ci];
                c.heat = c.heat.saturating_add(8).min(100);
                News::Repelled {
                    city: intent.city.clone(),
                    by: defender,
                    attacker: intent.power.clone(),
                }
            };
            self.tell_players(now, &news);
            out.push(WorldEvent { tick: now, news });
        }
        self.news.extend(out.iter().cloned());
        let excess = self.news.len().saturating_sub(NEWS_KEEP);
        self.news.drain(..excess);
        out
    }

    pub(crate) fn plan_moves(&mut self, now: u64, rng: &mut Rng) {
        for pi in 0..self.powers.len() {
            // Moves on the player's cities are announced apart, with more notice (see `empire`).
            let pending = (self.intents.iter()).filter(|i| i.due <= now + WARNING_TICKS);
            if pending.count() >= MAX_PENDING {
                return;
            }
            let power = &self.powers[pi];
            if power.id == crate::YOU {
                continue;
            }
            if power.cash < 1_500 || self.intents.iter().any(|i| i.power == power.id) {
                continue;
            }
            let owned: Vec<&City> = self.cities.iter().filter(|c| c.owner == power.id).collect();
            let homeless = owned.is_empty();
            if homeless {
                self.powers[pi].cash += 60;
            }
            let power = &self.powers[pi];
            let chance = appetite(power.personality) + if homeless { 40 } else { 0 };
            if rng.range(1, 1000) > chance {
                continue;
            }

            let mut targets: Vec<(&City, &City)> = Vec::new();
            for from in &owned {
                for to in self.neighbours(&from.id) {
                    if to.owner != power.id && !targets.iter().any(|(_, t)| t.id == to.id) {
                        targets.push((from, to));
                    }
                }
            }
            let launch = owned.iter().copied().next();
            for lost in self
                .cities
                .iter()
                .filter(|c| c.owner != power.id && power.home_states.contains(&c.state))
            {
                if !targets.iter().any(|(_, t)| t.id == lost.id) {
                    targets.push((launch.unwrap_or(lost), lost));
                }
            }
            targets.retain(|(_, t)| {
                t.owner != crate::YOU && !self.intents.iter().any(|i| i.city == t.id)
            });
            if targets.is_empty() {
                continue;
            }

            use Personality::*;
            match power.personality {
                Expansionist | Flashy | Merchant | TollKeeper => {
                    targets.sort_by_key(|(_, t)| (-t.income, t.id.clone()))
                }
                Chaotic => {}
                _ => targets.sort_by_key(|(_, t)| (self.defence(t), t.id.clone())),
            }
            let pick = rng.range(0, (targets.len().min(3) - 1) as i64) as usize;
            let (from, to) = targets[pick];
            let intent = Intent {
                power: power.id.clone(),
                from: from.id.clone(),
                city: to.id.clone(),
                due: now + WARNING_TICKS,
                stake: power.cash / 3,
            };
            self.powers[pi].cash -= intent.stake;
            self.warn_players(now, &intent);
            self.intents.push(intent);
        }
    }

    fn names(&self, power: &str) -> (String, String) {
        self.power(power)
            .map(|p| (p.name.en.clone(), p.name.fr.clone()))
            .unwrap_or_default()
    }

    fn city_name(&self, id: &str) -> String {
        self.cities
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.clone())
            .unwrap_or_default()
    }

    fn warn_players(&mut self, now: u64, intent: &Intent) {
        let (en, fr) = self.names(&intent.power);
        let city = self.city_name(&intent.city);
        let text = tx(
            format!("Word on the street: {en} are moving on {city}. Three nights, maybe less."),
            format!("La rue le dit : {fr} marchent sur {city}. Trois nuits, peut-être moins."),
        );
        for p in self.players.iter_mut().filter(|p| p.city == intent.city) {
            p.note(now, text.clone(), Tone::Plain);
        }
    }

    fn tell_players(&mut self, now: u64, news: &News) {
        let (city, text, tone) = match news {
            News::Takeover { city, to, .. } => {
                let (en, fr) = self.names(to);
                let name = self.city_name(city);
                (
                    city,
                    tx(
                        format!(
                            "{en} took {name} overnight. New flags on every corner. You answer to them now."
                        ),
                        format!(
                            "{fr} ont pris {name} cette nuit. Nouveaux drapeaux à chaque coin. Tu leur réponds maintenant."
                        ),
                    ),
                    Tone::Bad,
                )
            }
            News::Repelled { city, attacker, .. } => {
                let (en, fr) = self.names(attacker);
                let name = self.city_name(city);
                (
                    city,
                    tx(
                        format!("{en} hit {name} and got thrown back. Sirens till dawn."),
                        format!(
                            "{fr} ont frappé {name} et se sont fait repousser. Sirènes jusqu'à l'aube."
                        ),
                    ),
                    Tone::Plain,
                )
            }
        };
        for p in self.players.iter_mut().filter(|p| &p.city == city) {
            p.note(now, text.clone(), tone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::starting_world;

    #[test]
    fn every_city_has_three_neighbours() {
        let w = starting_world(1).unwrap();
        for c in &w.cities {
            let n = w.neighbours(&c.id);
            assert_eq!(n.len(), NEIGHBOURS);
            assert!(n.iter().all(|o| o.id != c.id));
        }
        let near: Vec<&str> = w.neighbours("nyc").iter().map(|c| c.id.as_str()).collect();
        assert!(near.contains(&"newark"));
    }

    #[test]
    fn moves_are_announced_before_they_land() {
        let mut w = starting_world(11).unwrap();
        let mut seen_intent = false;
        for _ in 0..24 * 8 {
            let before = w.intents.clone();
            w.tick();
            for e in w.news.iter().filter(|e| e.tick == w.tick) {
                let city = match &e.news {
                    News::Takeover { city, .. } | News::Repelled { city, .. } => city,
                };
                assert!(
                    before.iter().any(|i| &i.city == city),
                    "unannounced move on {city}"
                );
            }
            seen_intent |= !w.intents.is_empty();
            assert!(w.intents.len() <= MAX_PENDING);
        }
        assert!(seen_intent);
    }

    #[test]
    fn the_map_moves_but_nobody_swallows_it() {
        let mut w = starting_world(4).unwrap();
        let start: Vec<String> = w.cities.iter().map(|c| c.owner.clone()).collect();
        for _ in 0..24 * 30 {
            w.tick();
        }
        let flipped = w
            .cities
            .iter()
            .zip(&start)
            .filter(|(c, s)| &c.owner != *s)
            .count();
        assert!(flipped > 0, "a month passed and no city changed hands");
        let biggest = w
            .powers
            .iter()
            .map(|p| w.cities.iter().filter(|c| c.owner == p.id).count())
            .max()
            .unwrap();
        assert!(
            biggest < w.cities.len() / 2,
            "one power owns {biggest} cities"
        );
        assert!(w.news.len() <= NEWS_KEEP);
    }

    #[test]
    fn players_hear_about_moves_on_their_city() {
        let mut w = starting_world(11).unwrap();
        w.join("player-test-0001", "Kid", "", "philly").unwrap();
        w.powers.iter_mut().find(|p| p.id == "table").unwrap().cash = 50_000;
        w.intents.push(Intent {
            power: "table".into(),
            from: "nyc".into(),
            city: "philly".into(),
            due: w.tick + 1,
            stake: 1_000_000,
        });
        w.tick();
        let p = w.player("player-test-0001").unwrap();
        assert!(p.ledger.iter().any(|e| e.text.en.contains("Philadelphia")));
        assert!(w.news.iter().any(|e| matches!(&e.news, News::Takeover { city, .. } | News::Repelled { city, .. } if city == "philly")));
    }
}
