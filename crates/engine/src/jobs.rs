use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::player::{Act, Player, Tone, tx};
use crate::progress::EventKind;
use crate::world::Text;

pub const JOB_SLOTS: usize = 3;
const COOL_HEAT: u8 = 30;
const COOL_TICKS: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobKind {
    Dice,
    Collect,
    Recruit,
    TakeCorner,
    LayLow,
    Decide,
    Corners,
    Cash,
    Crew,
    Respect,
    Cool,
}

impl JobKind {
    pub const ALL: [JobKind; 11] = [
        JobKind::Dice,
        JobKind::Collect,
        JobKind::Recruit,
        JobKind::TakeCorner,
        JobKind::LayLow,
        JobKind::Decide,
        JobKind::Corners,
        JobKind::Cash,
        JobKind::Crew,
        JobKind::Respect,
        JobKind::Cool,
    ];

    fn effort(self) -> i64 {
        match self {
            JobKind::Dice | JobKind::LayLow | JobKind::Decide => 1,
            JobKind::TakeCorner | JobKind::Corners => 3,
            _ => 2,
        }
    }
}

impl From<Act> for JobKind {
    fn from(act: Act) -> JobKind {
        match act {
            Act::Dice => JobKind::Dice,
            Act::Collect => JobKind::Collect,
            Act::Recruit => JobKind::Recruit,
            Act::TakeCorner => JobKind::TakeCorner,
            Act::LayLow => JobKind::LayLow,
        }
    }
}

/// A short goal on the jobs board. `text` already has its target filled in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub kind: JobKind,
    pub text: Text,
    pub progress: u32,
    pub target: u32,
    pub cash: i64,
    pub rep: u32,
}

#[derive(Deserialize)]
struct Template {
    kind: JobKind,
    text: Text,
}

fn templates() -> &'static [Template] {
    static TEMPLATES: OnceLock<Vec<Template>> = OnceLock::new();
    TEMPLATES.get_or_init(|| {
        ron::from_str(include_str!("../../../data/jobs.ron")).expect("data/jobs.ron is valid")
    })
}

impl Player {
    pub(crate) fn count_job(&mut self, kind: JobKind) {
        for j in self.jobs.iter_mut().filter(|j| j.kind == kind) {
            j.progress += 1;
        }
    }

    pub(crate) fn cool_tick(&mut self) {
        let cool = self.heat < COOL_HEAT;
        for j in self.jobs.iter_mut().filter(|j| j.kind == JobKind::Cool) {
            j.progress = if cool { j.progress + 1 } else { 0 };
        }
    }

    /// Progress for goals measured on the player's state rather than counted.
    fn measured(&self, kind: JobKind) -> Option<u32> {
        match kind {
            JobKind::Corners => Some(self.corners),
            JobKind::Cash => Some(self.cash.clamp(0, u32::MAX as i64) as u32),
            JobKind::Crew => Some(self.crew.len() as u32),
            JobKind::Respect => Some(self.respect.max(0) as u32),
            _ => None,
        }
    }

    /// Pays every finished job, then fills the board back up.
    pub(crate) fn settle_jobs(&mut self, tick: u64) {
        if self.in_first_night() {
            return;
        }
        loop {
            for i in 0..self.jobs.len() {
                if let Some(p) = self.measured(self.jobs[i].kind) {
                    self.jobs[i].progress = p;
                }
            }
            let Some(i) = self.jobs.iter().position(|j| j.progress >= j.target) else {
                break;
            };
            let job = self.jobs.remove(i);
            self.pay_job(tick, job);
        }
        // Nothing left to take: a job that asks for more turf could never be finished.
        if self.holds_all() {
            self.jobs
                .retain(|j| !matches!(j.kind, JobKind::TakeCorner | JobKind::Corners));
        }
        while self.jobs.len() < JOB_SLOTS {
            let job = self.post_job();
            self.jobs.push(job);
        }
    }

    fn holds_all(&self) -> bool {
        self.corners as usize >= crate::hood::corners().len()
    }

    fn pay_job(&mut self, tick: u64, job: Job) {
        let lucky = self.luck().range(1, 6) == 1;
        let cash = if lucky { job.cash * 2 } else { job.cash };
        self.cash += cash;
        self.jobs_done += 1;
        let (en, fr) = if lucky {
            (
                " Pops doubled it: \"for going the extra mile.\"",
                " Pops a doublé la mise : « pour le zèle. »",
            )
        } else {
            ("", "")
        };
        self.note(
            tick,
            tx(
                format!("{}: done. +${cash}, +{} rep.{en}", job.text.en, job.rep),
                format!(
                    "{} : c'est fait. +{cash} $, +{} de réputation.{fr}",
                    job.text.fr, job.rep
                ),
            ),
            Tone::Good,
        );
        self.event(
            tick,
            EventKind::JobDone {
                job: job.text,
                cash,
                rep: job.rep,
                lucky,
            },
        );
        self.gain_rep(tick, job.rep);
    }

    fn post_job(&mut self) -> Job {
        let level = self.level() as i64;
        let crew = self.crew.len();
        let all_held = self.holds_all();
        let open: Vec<JobKind> = JobKind::ALL
            .into_iter()
            .filter(|k| !self.jobs.iter().any(|j| j.kind == *k))
            .filter(|k| match k {
                JobKind::Collect => self.corners > 0,
                JobKind::TakeCorner | JobKind::Corners => crew > 0 && !all_held,
                // No use asking for a pile there is no place to hide.
                JobKind::Cash => self.cash < self.stash_limit() / 2,
                JobKind::Recruit | JobKind::Crew => crew < self.crew_room(),
                _ => true,
            })
            .collect();
        let mut rng = self.luck();
        let kind = open[rng.range(0, open.len() as i64 - 1) as usize];
        let target = match kind {
            JobKind::Dice => rng.range(2, 4) as u32,
            JobKind::Collect => rng.range(2, 3) as u32,
            JobKind::LayLow => 2,
            JobKind::Recruit | JobKind::TakeCorner | JobKind::Decide => 1,
            JobKind::Corners => self.corners + 1,
            JobKind::Crew => crew as u32 + 1,
            JobKind::Cash => ((self.cash.max(0) + 150 + 50 * level + 49) / 50 * 50) as u32,
            JobKind::Respect => self.respect.max(0) as u32 + 8 + 2 * level as u32,
            JobKind::Cool => COOL_TICKS,
        };
        let options: Vec<&Template> = templates().iter().filter(|t| t.kind == kind).collect();
        let t = options[rng.range(0, options.len() as i64 - 1) as usize];
        let plural = if target == 1 { "" } else { "s" };
        let fill = |s: &str| s.replace("{n}", &target.to_string()).replace("{s}", plural);
        Job {
            kind,
            text: Text {
                en: fill(&t.text.en),
                fr: fill(&t.text.fr),
            },
            progress: self.measured(kind).unwrap_or(0),
            target,
            cash: (25 + 10 * level) * kind.effort() + 5 * rng.range(0, 4),
            rep: ((10 + 2 * level) * kind.effort()) as u32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{CrewMember, Trait};
    use crate::progress::street_player;
    use crate::rng::Rng;

    fn hire(p: &mut Player, name: &str) {
        p.crew.push(CrewMember {
            name: name.into(),
            trait_: Trait::Loyal,
            loyalty: 60,
            hurt: false,
        });
    }

    fn job(kind: JobKind, target: u32) -> Job {
        Job {
            kind,
            text: tx("test", "test"),
            progress: 0,
            target,
            cash: 50,
            rep: 10,
        }
    }

    #[test]
    fn every_kind_has_bilingual_templates() {
        for k in JobKind::ALL {
            let t: Vec<_> = templates().iter().filter(|t| t.kind == k).collect();
            assert!(!t.is_empty(), "{k:?}");
            assert!(
                t.iter()
                    .all(|t| !t.text.en.is_empty() && !t.text.fr.is_empty())
            );
        }
    }

    #[test]
    fn the_board_opens_after_the_first_night() {
        let mut w = crate::starting_world(9).unwrap();
        let id = "player-test-0001";
        w.join(id, "Kid", "", "philly").unwrap();
        w.choose(id, "stash", 0).unwrap();
        w.choose(id, "crew", 0).unwrap();
        assert!(w.player(id).unwrap().jobs.is_empty());
        w.choose(id, "brody", 0).unwrap();
        let jobs = &w.player(id).unwrap().jobs;
        assert_eq!(jobs.len(), JOB_SLOTS);
        for (i, j) in jobs.iter().enumerate() {
            assert!(jobs[i + 1..].iter().all(|o| o.kind != j.kind));
            assert!(j.progress < j.target && j.cash > 0 && j.rep > 0);
            assert!(!j.text.en.contains("{n}") && !j.text.fr.contains("{n}"));
        }
    }

    #[test]
    fn posted_jobs_are_never_already_done_and_are_reproducible() {
        for corners in [0, 1, 4] {
            for crew in [0, 2, 12] {
                for rep in [0, 200, 6000] {
                    let mut p = street_player();
                    p.corners = corners;
                    p.rep = rep;
                    p.cash = 37 * rep as i64;
                    p.respect = -5;
                    for i in 0..crew {
                        hire(&mut p, &format!("Hand {i}"));
                    }
                    let mut twin = p.clone();
                    p.settle_jobs(0);
                    twin.settle_jobs(0);
                    assert_eq!(p.jobs, twin.jobs);
                    assert!(p.jobs.iter().all(|j| j.progress < j.target), "{:?}", p.jobs);
                    if corners == 0 {
                        assert!(p.jobs.iter().all(|j| j.kind != JobKind::Collect));
                    }
                    if crew == 0 {
                        assert!(p.jobs.iter().all(|j| j.kind != JobKind::TakeCorner));
                    }
                }
            }
        }
    }

    #[test]
    fn finishing_a_job_pays_and_posts_a_new_one() {
        let mut p = street_player();
        p.jobs = vec![job(JobKind::LayLow, 2), job(JobKind::Cash, 10_000)];
        p.hustle = 6;
        let mut rng = Rng::for_tick(1, 1);
        p.act(1, &mut rng, Act::LayLow).unwrap();
        assert_eq!(p.jobs[0].progress, 1);
        assert_eq!(p.jobs.len(), JOB_SLOTS);
        let (cash, rep) = (p.cash, p.rep);
        p.act(1, &mut rng, Act::LayLow).unwrap();
        assert_eq!(p.jobs_done, 1);
        assert_eq!(p.jobs.len(), JOB_SLOTS);
        assert!(
            p.jobs
                .iter()
                .all(|j| j.kind != JobKind::LayLow || j.progress == 0)
        );
        let paid = p
            .events
            .iter()
            .find_map(|e| match &e.kind {
                EventKind::JobDone { cash, lucky, .. } => Some((*cash, *lucky)),
                _ => None,
            })
            .unwrap();
        assert_eq!(paid.0, if paid.1 { 100 } else { 50 });
        assert_eq!(p.cash, cash + paid.0);
        assert!(p.rep >= rep + 10 + 2);
        assert!(
            p.ledger
                .iter()
                .any(|e| e.text.en.starts_with("test: done."))
        );
    }

    #[test]
    fn measured_jobs_finish_on_their_own() {
        let mut p = street_player();
        p.jobs = vec![job(JobKind::Cash, 500), job(JobKind::Corners, 2)];
        p.cash = 499;
        p.corners = 1;
        p.settle_jobs(1);
        assert_eq!(p.jobs_done, 0);
        assert_eq!(p.jobs[0].progress, 499);
        p.corners = 2;
        p.cash = 520;
        p.settle_jobs(2);
        assert_eq!(p.jobs_done, 2);
    }

    #[test]
    fn cool_streak_restarts_when_heat_climbs() {
        let mut p = street_player();
        p.jobs = vec![job(JobKind::Cool, COOL_TICKS)];
        p.heat = 10;
        p.cool_tick();
        p.cool_tick();
        assert_eq!(p.jobs[0].progress, 2);
        p.heat = 50;
        p.cool_tick();
        assert_eq!(p.jobs[0].progress, 0);
    }

    #[test]
    fn a_lost_corner_fight_does_not_count() {
        let mut p = street_player();
        hire(&mut p, "Tommy");
        p.heat = 100;
        p.respect = -500;
        p.jobs = vec![job(JobKind::TakeCorner, 1)];
        p.hustle = 2;
        p.act(1, &mut Rng::for_tick(3, 3), Act::TakeCorner).unwrap();
        assert_eq!(p.corners, 0);
        assert_eq!(p.jobs_done, 0);
    }
}
