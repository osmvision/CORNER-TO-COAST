//! The week in the neighbourhood: what changed hands, what it cost, and what to do next.
//!
//! Every in-game week (`TICKS_PER_WEEK` ticks) closes with a `WeekReport` the newspaper prints.
//! `Player::goal` is the one clear next step the paper and the file panel point to.

use serde::{Deserialize, Serialize};

use crate::calendar::TICKS_PER_WEEK;
use crate::hood::{Corner, Holder, corner, corners};
use crate::player::{Player, ThreatKind, Tone, tx};
use crate::world::Text;

/// How the neighbourhood stood when the week began.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WeekMark {
    pub week: u64,
    pub cash: i64,
    pub heat: u8,
    pub respect: i32,
    pub hood: Vec<(String, Holder)>,
}

/// A corner that changed hands during the week.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub corner: String,
    pub from: Holder,
    pub to: Holder,
}

/// What the paper prints about the player's neighbourhood at the end of a week.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeekReport {
    pub week: u64,
    /// The tick the week closed on, so the app can tell a fresh report from one already read.
    pub tick: u64,
    pub cash: i64,
    pub heat: i64,
    pub respect: i64,
    pub held: u32,
    /// What the held corners paid when the week closed.
    #[serde(default)]
    pub take: i64,
    /// The crew's part of it, and what there was no place to hide.
    #[serde(default)]
    pub cut: i64,
    #[serde(default)]
    pub walked: i64,
    pub changes: Vec<Change>,
    pub goal: Text,
}

/// Reports kept for the paper.
const KEEP: usize = 4;

impl Player {
    fn mark(&self, week: u64) -> WeekMark {
        WeekMark {
            week,
            cash: self.cash,
            heat: self.heat,
            respect: self.respect,
            hood: self.hood.iter().map(|s| (s.id.clone(), s.holder)).collect(),
        }
    }

    pub(crate) fn open_week(&mut self, tick: u64) {
        self.week_mark = Some(self.mark(tick / TICKS_PER_WEEK + 1));
    }

    /// Called every tick: starts the first week, and closes each week on its last tick.
    pub(crate) fn week_tick(&mut self, tick: u64) {
        let week = tick / TICKS_PER_WEEK + 1;
        let Some(m) = self.week_mark.take() else {
            self.week_mark = Some(self.mark(week));
            return;
        };
        if m.week == week {
            self.week_mark = Some(m);
            return;
        }
        // Payday: every held corner pays its take, the crew has its cut, what cannot be hidden
        // walks. The hurt crew is back on its feet once the fights are over (see `crew`).
        let full = self.weekly_take();
        let take = self.till(full, self.crew_cut());
        let cut = take * self.crew_cut() / 100;
        self.cash += take - cut;
        let room = self.room_week(tick);
        let walked = self.walks_off();
        self.cash -= walked;
        self.settling = self.settling.saturating_sub(1);
        let changes: Vec<Change> = m
            .hood
            .iter()
            .filter_map(|(id, from)| {
                let to = self.holder(id);
                (to != *from).then(|| Change {
                    corner: id.clone(),
                    from: *from,
                    to,
                })
            })
            .collect();
        let report = WeekReport {
            week: m.week,
            tick,
            cash: self.cash - m.cash,
            heat: self.heat as i64 - m.heat as i64,
            respect: (self.respect - m.respect) as i64,
            held: self.corners,
            take,
            cut,
            walked,
            changes,
            goal: self.goal(),
        };
        let gained = report
            .changes
            .iter()
            .filter(|c| c.to == Holder::You)
            .count();
        let lost = report
            .changes
            .iter()
            .filter(|c| c.from == Holder::You)
            .count();
        let n = m.week;
        let mut text = if gained + lost == 0 {
            tx(
                format!(
                    "Week {n} is in the paper. No corner changed hands. Your corners paid ${take}."
                ),
                format!(
                    "La semaine {n} est dans le journal. Aucun coin n'a changé de main. Tes coins ont rapporté {take} $."
                ),
            )
        } else {
            tx(
                format!(
                    "Week {n} is in the paper: corners taken {gained}, lost {lost}. Your corners paid ${take}."
                ),
                format!(
                    "La semaine {n} est dans le journal : coins pris {gained}, perdus {lost}. Tes coins ont rapporté {take} $."
                ),
            )
        };
        if cut > 0 {
            text.en.push_str(&format!(" The crew's cut: ${cut}."));
            text.fr
                .push_str(&format!(" La part de l'équipe : {cut} $."));
        }
        if room > 0 {
            text.en.push_str(&format!(" The back room: ${room}."));
            text.fr.push_str(&format!(" L'arrière-salle : {room} $."));
        }
        if walked > 0 {
            let room = self.stash_limit();
            text.en.push_str(&format!(
                " You can hide ${room}; ${walked} of the rest grew legs. A front or a safehouse holds more."
            ));
            text.fr.push_str(&format!(
                " Tu peux cacher {room} $ ; du reste, {walked} $ se sont envolés. Une façade ou une cache en garde plus."
            ));
        }
        self.note(tick, text, Tone::Plain);
        self.weeks.push(report);
        if self.weeks.len() > KEEP {
            self.weeks.remove(0);
        }
        self.week_mark = Some(self.mark(week));
    }

    /// The corner the goal is about, unless something more pressing than turf comes first.
    pub fn goal_corner(&self) -> Option<&'static Corner> {
        if self.situation.is_some() || self.threat.is_some() {
            return None;
        }
        if let Some(c) = self.nemesis.as_ref().and_then(|n| n.coming.as_ref()) {
            return corner(&c.corner);
        }
        // What can be done comes before what can only be waited for.
        corners()
            .iter()
            .find(|c| self.settling == 0 && self.holder(&c.id) == Holder::Open)
            .or_else(|| {
                corners()
                    .iter()
                    .filter(|c| self.settling == 0 && self.holder(&c.id) != Holder::You)
                    .min_by_key(|c| c.guard)
            })
            .or_else(|| self.contested.as_deref().and_then(corner))
    }

    /// The one thing worth doing next, in plain words. `{corner}`, `{power}` and `{rival}` are filled
    /// in already where the engine knows them; the app fills the gang names.
    pub fn goal(&self) -> Text {
        if self.situation.is_some() {
            return tx(
                "Someone is waiting on your answer.",
                "Quelqu'un attend ta réponse.",
            );
        }
        if let Some(t) = self.threat {
            return match t.kind {
                ThreatKind::Raid => tx(
                    "The judge has signed a raid. Take one card off the wall at the precinct.",
                    "Le juge a signé une descente. Enlève une carte du mur au commissariat.",
                ),
                ThreatKind::Rivals => tx(
                    "{rival} soldiers are counting your corners. Earn respect before they move.",
                    "Les soldats de {rival} comptent tes coins. Gagne du respect avant qu'ils bougent.",
                ),
            };
        }
        if self.foe_warned() {
            return self.name_foe(tx(
                "{foe} is coming for {foe_corner} within the week.",
                "{foe_corner} : {foe} arrive dans la semaine.",
            ));
        }
        if let Some(c) = self.goal_corner() {
            let (en, fr) = (&c.name.en, &c.name.fr);
            let who = match self.holder(&c.id) {
                Holder::You => {
                    return tx(
                        format!("Hold {en}: the crew that lost it wants it back."),
                        format!("{fr} : tiens bon, l'équipe qui l'a perdu veut le récupérer."),
                    );
                }
                // Friday's loser knows who took it, and that he can't be there all the time.
                Holder::Open if c.id == "stoop" && self.has_flag("lost_friday") => {
                    return tx(
                        format!("Take {en} back. Marcus's men only watch it at night."),
                        format!(
                            "{fr} : reprends-le. Les hommes de Marcus ne le gardent que la nuit."
                        ),
                    );
                }
                Holder::Open => {
                    return tx(
                        format!("Take {en}: nobody holds it yet."),
                        format!("{fr} : personne ne le tient encore. Prends-le."),
                    );
                }
                Holder::Owner => "{power}",
                Holder::Rival => "{rival}",
            };
            return tx(
                format!("Take {en} from {who}."),
                format!("{fr} : prends-le à {who}."),
            );
        }
        if self.settling > 0 {
            let n = self.settling;
            if let Some(goal) = self.room_goal(n) {
                return goal;
            }
            return tx(
                format!("Your crew is settling in. Weeks to go: {n}. Collect, or cool off."),
                format!(
                    "Ton équipe s'installe. Semaines à attendre : {n}. Encaisse, ou fais-toi oublier."
                ),
            );
        }
        tx(
            "The whole neighbourhood is yours. The city is next.",
            "Tout le quartier est à toi. La ville est la prochaine étape.",
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::hood::{Approach, Holder};
    use crate::player::Player;
    use crate::rng::Rng;

    #[test]
    fn a_week_closes_with_what_changed_and_a_goal() {
        let mut p = Player::new(
            "player-week-0001".into(),
            "Kid".into(),
            String::new(),
            "philly".into(),
            0,
        );
        p.situation = None;
        p.cash = 1000;
        let mut rng = Rng::for_tick(7, 7);
        p.tick(1, &mut rng);
        p.situation = None;
        p.threat = None;
        while p.holder("kim") != Holder::You {
            p.hustle = 7;
            p.take(2, &mut rng, "kim", Approach::Pay).unwrap();
        }
        assert!(
            p.goal().en.starts_with("Take Dutch's stoop"),
            "{}",
            p.goal().en
        );
        p.situation = None;
        p.threat = None;
        p.tick(24, &mut rng);
        let r = p.weeks.last().expect("week 1 closed");
        assert_eq!(r.week, 1);
        assert_eq!(r.take, 120, "Kim's Grocery pays its take at week's end");
        assert!(
            r.changes
                .iter()
                .any(|c| c.corner == "kim" && c.from == Holder::Open && c.to == Holder::You)
        );
        assert!(
            p.ledger
                .iter()
                .any(|e| e.text.en.starts_with("Week 1 is in the paper"))
        );
        for t in 25..=48 {
            p.situation = None;
            p.threat = None;
            p.tick(t, &mut rng);
        }
        let r = p.weeks.last().expect("week 2 closed");
        assert_eq!(r.week, 2);
        assert!(r.changes.is_empty(), "{:?}", r.changes);
    }
}
