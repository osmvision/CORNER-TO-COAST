//! The clock of a life, and its calendar: what the last weeks left, and what the next ones hold.
//!
//! `World::agenda` reads the dates the rest of the engine already keeps; it decides nothing. What
//! the character would know is named. An old choice on its way back is a question mark, without a
//! word about what or who, and luck is never announced.

use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::campaign::{CHILDHOOD_WEEKS, OLD_AGE_YEAR};
use crate::hood::{Holder, corner};
use crate::player::{Player, Stage, ThreatKind, Tone, tx};
use crate::runs::good;
use crate::world::{Text, World};

/// One real hour is one tick; 24 ticks make one in-game week.
pub const TICKS_PER_WEEK: u64 = 24;
const HOURS_PER_TICK: i64 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDate {
    pub week: u64,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// 0 = Monday … 6 = Sunday
    pub weekday: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Era {
    Vacuum,
    WhiteWave,
    Crackdown,
    Wars,
    Reckoning,
    Millennium,
}

pub fn date_at(tick: u64) -> GameDate {
    let start = NaiveDate::from_ymd_opt(1980, 1, 1).expect("valid start date");
    let date = start + Duration::days(tick as i64 * HOURS_PER_TICK / 24);
    GameDate {
        week: tick / TICKS_PER_WEEK + 1,
        year: date.year(),
        month: date.month(),
        day: date.day(),
        weekday: date.weekday().num_days_from_monday(),
    }
}

/// The real calendar day (UTC) for a Unix time, used for the daily shift.
pub fn real_day(unix_secs: u64) -> u32 {
    (unix_secs / 86_400) as u32
}

pub fn era_at(tick: u64) -> Era {
    match date_at(tick).year {
        ..=1982 => Era::Vacuum,
        1983..=1985 => Era::WhiteWave,
        1986..=1989 => Era::Crackdown,
        1990..=1994 => Era::Wars,
        1995..=1999 => Era::Reckoning,
        _ => Era::Millennium,
    }
}

/// Days since a new moon, 0 to 29: the real moon of that night.
pub fn moon_at(tick: u64) -> u8 {
    // 17 January 1980 was a new moon; a month of the moon is 29.53 days.
    let days = tick as i64 * HOURS_PER_TICK / 24 - 16;
    ((days * 100).rem_euclid(2_953) / 100) as u8
}

/// Turns the calendar looks ahead; only a birthday, a new era and a cell door go further.
pub const AHEAD: u64 = 8;

/// How much the character knows about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sure {
    Known,
    /// Said on the street, or true only if things go on like this.
    Rumour,
    /// Something is coming: neither what nor who.
    Unknown,
}

/// The sticker on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sticker {
    Judge,
    Rivals,
    /// The rival in person.
    Foe,
    /// A gang moves on one of the player's cities.
    Attack,
    /// The way out of a cell: the player's, or one of the crew's.
    Gate,
    Home,
    Mend,
    Truck,
    Price,
    Pact,
    War,
    City,
    Corner,
    Birthday,
    Era,
    GrownUp,
    Unknown,
    // Behind the player.
    Took,
    Lost,
    Good,
    Bad,
    Quiet,
}

/// Where something can be done about it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Go {
    Nowhere,
    /// A city on the map.
    City(String),
    /// Down into the player's own streets.
    Street,
    /// A corner of the neighbourhood.
    Corner(String),
    Crew,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Upcoming {
    /// Turns from now: weeks, or years in the last chapter. At least 1.
    pub turns: u64,
    pub tick: u64,
    pub what: Sticker,
    pub sure: Sure,
    /// 0 is good to know, 1 useful, 2 big, 3 a danger with a date.
    pub level: u8,
    pub tone: Tone,
    /// Two or three words, for the sticker.
    pub name: Text,
    /// One or two sentences.
    pub line: Text,
    pub go: Go,
}

/// A turn already played, and the one thing worth keeping of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lived {
    /// Turns ago, at least 1.
    pub ago: u64,
    pub what: Sticker,
    pub tone: Tone,
    pub cash: i64,
    pub line: Option<Text>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Agenda {
    /// A turn is a year.
    pub yearly: bool,
    /// Oldest first.
    pub past: Vec<Lived>,
    /// Soonest first, and the most serious first within a turn.
    pub next: Vec<Upcoming>,
}

impl Agenda {
    /// The one the masthead counts down to: a danger before anything else, then what is big, then
    /// what is useful, and an old story when there is nothing better to say.
    pub fn headline(&self) -> Option<&Upcoming> {
        let first = |sure: bool, level: u8| {
            (self.next.iter()).find(|u| (u.sure != Sure::Unknown) == sure && u.level >= level)
        };
        (first(true, 3).or_else(|| first(true, 2)))
            .or_else(|| first(true, 1))
            .or_else(|| first(false, 0))
    }
}

/// Collects what is ahead, and counts the turns to it.
struct Page {
    now: u64,
    yearly: bool,
    next: Vec<Upcoming>,
}

impl Page {
    /// How many turns the player ends before `tick` has come.
    fn turns(&self, tick: u64) -> u64 {
        if self.yearly {
            (date_at(tick).year - date_at(self.now).year).max(1) as u64
        } else {
            (tick.div_ceil(TICKS_PER_WEEK))
                .saturating_sub(self.now / TICKS_PER_WEEK)
                .max(1)
        }
    }

    fn add(
        &mut self,
        tick: u64,
        what: Sticker,
        (level, tone): (u8, Tone),
        name: Text,
        line: Text,
    ) -> &mut Upcoming {
        self.next.push(Upcoming {
            turns: self.turns(tick),
            tick,
            what,
            sure: Sure::Known,
            level,
            tone,
            name,
            line,
            go: Go::Nowhere,
        });
        self.next.last_mut().expect("just added")
    }
}

/// The first turn that starts in a year.
fn new_year(year: i32) -> u64 {
    let start = NaiveDate::from_ymd_opt(1980, 1, 1).expect("valid start date");
    let day = NaiveDate::from_ymd_opt(year, 1, 1).expect("valid year");
    ((day - start).num_days().max(0) as u64).div_ceil(7) * TICKS_PER_WEEK
}

impl World {
    /// The player's calendar, from what they know today.
    pub fn agenda(&self, p: &Player) -> Agenda {
        let yearly = p.life.stage == Stage::LastChapter;
        let mut agenda = Agenda {
            yearly,
            past: if yearly {
                p.years_lived()
            } else {
                p.weeks_lived(self.tick)
            },
            next: Vec::new(),
        };
        if p.campaign_over() || p.life.fallen.is_some() {
            return agenda;
        }
        let mut page = Page {
            now: self.tick,
            yearly,
            next: Vec::new(),
        };
        self.dangers(p, &mut page);
        self.business(p, &mut page);
        p.people(&mut page);
        p.old_stories(&mut page);
        p.milestones(&mut page);
        page.next.retain(|u| {
            u.turns <= AHEAD || matches!(u.what, Sticker::Gate | Sticker::Birthday | Sticker::Era)
        });
        for u in &mut page.next {
            u.name = p.says(&u.name);
            u.line = p.says(&u.line);
        }
        (page.next).sort_by_key(|u| (u.turns, std::cmp::Reverse(u.level)));
        agenda.next = page.next;
        agenda
    }

    fn dangers(&self, p: &Player, page: &mut Page) {
        let bad = (3, Tone::Bad);
        // Once it stands at the door it is a card to answer, not a date any more.
        match p.threat.filter(|_| !p.threat_at_door()) {
            Some(t) if t.kind == ThreatKind::Raid => {
                page.add(
                    t.due,
                    Sticker::Judge,
                    bad,
                    tx("The judge", "Le juge"),
                    tx(
                        "The judge has signed: the police come through your door. Take a card off their wall first, and it is off.",
                        "Le juge a signé : la police va passer ta porte. Fais tomber une pièce de leur mur avant, et c'est annulé.",
                    ),
                )
                .go = Go::Street;
            }
            Some(t) => {
                let line = if p.corners > 0 {
                    p.name_corner(tx(
                        "{rival} soldiers are coming for {corner}. With enough respect, they keep walking.",
                        "Des soldats de {rival} arrivent. Leur cible : {corner}. Avec assez de respect, ils passent leur chemin.",
                    ))
                } else {
                    tx(
                        "{rival} soldiers are coming. With enough respect, they keep walking.",
                        "Des soldats de {rival} arrivent. Avec assez de respect, ils passent leur chemin.",
                    )
                };
                page.add(
                    t.due,
                    Sticker::Rivals,
                    bad,
                    tx("Rival soldiers", "Les rivaux"),
                    line,
                )
                .go = Go::Corner(String::new());
            }
            None => {}
        }
        // Nobody gets a visit in a cell.
        let visit = (p.nemesis.as_ref())
            .and_then(|n| Some((n, n.coming.as_ref()?)))
            .filter(|_| !p.in_prison() && !page.yearly)
            .filter(|_| p.situation.as_deref() != Some(crate::nemesis::DOOR));
        if let Some((n, c)) = visit
            && let Some(at) = corner(&c.corner)
        {
            let boss = n.boss();
            let who = boss.split_whitespace().next().unwrap_or(boss);
            page.add(
                c.due,
                Sticker::Foe,
                bad,
                tx(format!("{who} is coming"), format!("{who} débarque")),
                tx(
                    format!(
                        "{boss} is coming for {}. A strong crew keeps it.",
                        at.name.en
                    ),
                    format!(
                        "{boss} vient te prendre un coin : {}. Une équipe solide le garde.",
                        at.name.fr
                    ),
                ),
            )
            .go = Go::Corner(c.corner.clone());
        }
        for i in (self.intents.iter()).filter(|i| p.empire.hold(&i.city).is_some()) {
            let city = self.town(&i.city);
            let who = self
                .power(&i.power)
                .map(|w| w.name.clone())
                .unwrap_or_default();
            page.add(
                i.due,
                Sticker::Attack,
                bad,
                tx(format!("Attack on {city}"), format!("Attaque : {city}")),
                tx(
                    format!(
                        "{} are moving on {city}. Get it ready before they do.",
                        who.en
                    ),
                    format!(
                        "On va attaquer {city}. Qui vient : {}. Prépare la ville avant.",
                        who.fr
                    ),
                ),
            )
            .go = Go::City(i.city.clone());
        }
    }

    fn business(&self, p: &Player, page: &mut Page) {
        let (good_news, plain) = ((1, Tone::Good), (1, Tone::Plain));
        // A truck standing still waits for the player's word, not for a date.
        if let Some(h) = (p.runs.road.as_ref()).filter(|h| h.stop.is_none())
            && let Some(g) = good(&h.plan.good)
        {
            let city = self.town(&h.plan.to);
            page.add(
                h.due,
                Sticker::Truck,
                good_news,
                tx("The truck", "Le camion"),
                tx(
                    format!("Your load of {} gets to {city}.", g.load.en),
                    format!("Ton chargement arrive à {city} : {}.", g.load.fr),
                ),
            )
            .go = Go::City(h.plan.to.clone());
        }
        if let Some(r) = (p.runs.rumour.as_ref()).filter(|r| r.until > self.tick + 1)
            && let Some(g) = good(&r.good)
        {
            let city = self.town(&r.city);
            let (en, fr) = (&g.load.en, &g.load.fr);
            let (tick, line) = match (r.from > self.tick, r.up) {
                (true, true) => (
                    r.from,
                    tx(
                        format!("They say {city} is about to run out of {en}. They will pay more."),
                        format!("On dit que {city} va manquer de {fr}. Ils paieront plus cher."),
                    ),
                ),
                (true, false) => (
                    r.from,
                    tx(
                        format!(
                            "They say a whole train of {en} is heading for {city}. Prices will drop."
                        ),
                        format!(
                            "On dit qu'un train entier de {fr} arrive à {city}. Les prix vont chuter."
                        ),
                    ),
                ),
                (false, true) => (
                    r.until - 1,
                    tx(
                        format!("Last week {city} pays more for {en}."),
                        format!("Dernière semaine où {city} paie plus cher : {fr}."),
                    ),
                ),
                (false, false) => (
                    r.until - 1,
                    tx(
                        format!("{city} should be done with its pile of {en}. Prices go back up."),
                        format!(
                            "{city} devrait avoir écoulé son stock : {fr}. Les prix remontent."
                        ),
                    ),
                ),
            };
            let u = page.add(
                tick,
                Sticker::Price,
                (0, Tone::Plain),
                tx("Word on the street", "Le bruit court"),
                line,
            );
            u.sure = Sure::Rumour;
            u.go = Go::City(r.city.clone());
        }
        for k in (p.empire.pacts.iter()).filter(|k| k.until > self.tick) {
            let who = self
                .power(&k.power)
                .map(|w| w.name.clone())
                .unwrap_or_default();
            page.add(
                k.until,
                Sticker::Pact,
                plain,
                tx("End of a pact", "Fin d'un pacte"),
                tx(
                    format!(
                        "Your word with {} runs out. After that, everything is allowed again.",
                        who.en
                    ),
                    format!(
                        "Votre parole ne tient plus : {}. Après, tout est de nouveau permis.",
                        who.fr
                    ),
                ),
            );
        }
        if let Some(w) = &p.empire.war {
            let city = self.town(&w.city);
            let pace =
                (self.table().forecast(p, &w.city, w.plan, &w.lead)).and_then(|f| f.weeks(w.front));
            if let Some(n) = pace {
                let sure = if w.front >= 100 {
                    Sure::Known
                } else {
                    Sure::Rumour
                };
                let u = page.add(
                    self.tick + n.max(1) as u64 * TICKS_PER_WEEK,
                    Sticker::War,
                    good_news,
                    tx(format!("{city} falls"), format!("{city} tombe")),
                    tx(
                        format!("If the fight goes on like this, {city} is yours that week."),
                        format!(
                            "Si la bagarre continue comme ça, {city} est à toi cette semaine-là."
                        ),
                    ),
                );
                u.sure = sure;
                u.go = Go::City(w.city.clone());
            }
        } else if p.empire.settle_until > self.tick {
            page.add(
                p.empire.settle_until,
                Sticker::City,
                good_news,
                tx("The next city", "La prochaine ville"),
                tx(
                    "Your last city has calmed down. The gang can go after another one.",
                    "Ta dernière ville s'est calmée. Le gang peut en viser une autre.",
                ),
            );
        }
    }

    fn town(&self, id: &str) -> String {
        (self.cities.iter().find(|c| c.id == id)).map_or_else(String::new, |c| c.name.clone())
    }
}

/// "Ray", "Ray, Dee" ...
fn names(who: &[&str]) -> String {
    who.join(", ")
}

impl Player {
    fn people(&self, page: &mut Page) {
        let now = page.now;
        let weeks = |n: u8| now + u64::from(n) * TICKS_PER_WEEK;
        if let Some(until) = self.life.prison_until {
            page.add(
                until,
                Sticker::Gate,
                (2, Tone::Good),
                tx("You get out", "Ta sortie"),
                tx(
                    "The gate opens and the street is yours to walk again.",
                    "La grille s'ouvre, et tu retrouves la rue.",
                ),
            );
        }
        for i in &self.law.inside {
            let who = i.member.first_name();
            page.add(
                i.until,
                Sticker::Home,
                (1, Tone::Good),
                tx(format!("{who} comes home"), format!("Retour : {who}")),
                tx(
                    format!("{who} did that time for you and never said a word. Out this week, and back in the crew."),
                    format!("{who} a fait cette peine pour toi sans dire un mot. Sortie cette semaine, retour dans l'équipe."),
                ),
            )
            .go = Go::Crew;
        }
        for m in self.crew.iter().filter(|m| m.away > 0) {
            let who = m.first_name();
            page.add(
                weeks(m.away),
                Sticker::Home,
                (1, Tone::Good),
                tx(format!("{who} gets out"), format!("Sortie : {who}")),
                tx(
                    format!("{who} is out of the cell that week. Pay the bail and it is today."),
                    format!("{who} sort de cellule cette semaine-là. Paie la caution, et c'est aujourd'hui."),
                ),
            )
            .go = Go::Crew;
        }
        for n in 1..=AHEAD as u8 {
            let who: Vec<&str> = (self.crew.iter())
                .filter(|m| m.away == 0 && if m.hurt { n == 1 } else { m.weak == n })
                .map(|m| m.first_name())
                .collect();
            if !who.is_empty() {
                let who = names(&who);
                page.add(
                    weeks(n),
                    Sticker::Mend,
                    (0, Tone::Good),
                    tx("Back on their feet", "De nouveau debout"),
                    tx(
                        format!("Healed by then: {who}."),
                        format!("Remis d'ici là : {who}."),
                    ),
                )
                .go = Go::Crew;
            }
        }
        // `settling` also counts down once there is nothing left to take.
        let more = self.hood.iter().any(|s| s.holder != Holder::You);
        if self.settling > 0 && more {
            page.add(
                weeks(self.settling),
                Sticker::Corner,
                (1, Tone::Good),
                tx("Room for a corner", "Un coin de plus"),
                tx(
                    "Your crew has the last corner in hand. You can go for another.",
                    "Ton équipe tient bien le dernier coin. Tu peux en prendre un autre.",
                ),
            )
            .go = Go::Corner(String::new());
        }
    }

    /// Whatever the player set in motion and does not see coming: one question mark a turn.
    fn old_stories(&self, page: &mut Page) {
        let now = page.now;
        let mut due: Vec<u64> = (self.scheduled.iter())
            .filter(|d| (d.who.as_ref()).is_none_or(|w| self.crew.iter().any(|m| &m.name == w)))
            .map(|d| d.due)
            .collect();
        if !self.in_prison() {
            due.extend(self.echoes_ahead(now));
        }
        due.extend(self.law.asleep.iter().map(|(t, _)| *t));
        // The handshake with the rival has an end, and nobody said when.
        due.extend(
            self.nemesis
                .as_ref()
                .and_then(|n| n.truce)
                .filter(|t| *t > now),
        );
        due.sort_unstable();
        let mut last = 0;
        for tick in due {
            if std::mem::replace(&mut last, page.turns(tick)) == page.turns(tick) {
                continue;
            }
            let (name, line) = match last % 3 {
                0 => (
                    tx("An old story", "Une vieille histoire"),
                    tx(
                        "Something you did is on its way back. What, and who, you will see.",
                        "Un truc que tu as fait est en train de revenir. Quoi, et qui, tu verras bien.",
                    ),
                ),
                1 => (
                    tx("Someone remembers", "Quelqu'un se souvient"),
                    tx(
                        "Someone hasn't forgotten. You don't know who.",
                        "Quelqu'un n'a pas oublié. Tu ne sais pas qui.",
                    ),
                ),
                _ => (
                    tx("Unfinished business", "Un compte à régler"),
                    tx(
                        "One of your choices has not said its last word.",
                        "Un de tes choix n'a pas dit son dernier mot.",
                    ),
                ),
            };
            page.add(tick, Sticker::Unknown, (0, Tone::Plain), name, line)
                .sure = Sure::Unknown;
        }
    }

    fn milestones(&self, page: &mut Page) {
        let year = date_at(page.now).year;
        if self.life.stage == Stage::Childhood {
            page.add(
                self.joined + CHILDHOOD_WEEKS * TICKS_PER_WEEK,
                Sticker::GrownUp,
                (1, Tone::Plain),
                tx("They know you", "On te connaît"),
                tx(
                    "Your first chapter closes there. After it, you are a corner kid, and people know your name.",
                    "Ton premier chapitre se ferme là. Après, tu es [un gamin|une gamine] du coin, et on connaît ton nom.",
                ),
            );
        }
        // Lives are counted in calendar years: everybody is a year older on New Year's Day.
        let age = self.life.age.saturating_add(1);
        let tick = new_year(year + 1);
        let near = page.turns(tick) <= 4;
        page.add(
            tick,
            Sticker::Birthday,
            (u8::from(near), Tone::Plain),
            tx(format!("You turn {age}"), format!("Tes {age} ans")),
            tx(
                "A new year, a year older, and the old one in the paper.",
                "Une nouvelle année, un an de plus, et l'ancienne dans le journal.",
            ),
        );
        let old = year + 1..=OLD_AGE_YEAR;
        let Some(turn) = old
            .into_iter()
            .find(|y| *y == OLD_AGE_YEAR || era_at(new_year(*y)) != era_at(page.now))
        else {
            return;
        };
        let (name, line) = if turn == OLD_AGE_YEAR {
            (
                tx("The last chapter", "Le dernier chapitre"),
                tx(
                    "From then on you are old, and every turn is a whole year.",
                    "À partir de là, tu as vieilli, et chaque tour dure une année entière.",
                ),
            )
        } else {
            (
                tx("New times", "Une autre époque"),
                tx(
                    "The street changes, and what it wants from you changes too.",
                    "La rue change, et ce qu'elle attend de toi aussi.",
                ),
            )
        };
        page.add(new_year(turn), Sticker::Era, (0, Tone::Plain), name, line);
    }

    /// The last few weeks, each with the one thing worth keeping.
    fn weeks_lived(&self, now: u64) -> Vec<Lived> {
        let week = now / TICKS_PER_WEEK + 1;
        (self.weeks.iter())
            .filter(|r| r.week < week)
            .map(|r| {
                let turf = |mine: bool| {
                    let names: Vec<&Text> = (r.changes.iter())
                        .filter(|c| Holder::You == if mine { c.to } else { c.from })
                        .filter_map(|c| Some(&corner(&c.corner)?.name))
                        .collect();
                    let join = |f: fn(&Text) -> &str| {
                        names.iter().map(|t| f(t)).collect::<Vec<_>>().join(", ")
                    };
                    (!names.is_empty()).then(|| (join(|t| &t.en), join(|t| &t.fr)))
                };
                let told = |tone: Tone| {
                    let from = r.tick.saturating_sub(TICKS_PER_WEEK);
                    (self.ledger.iter().rev())
                        .find(|e| e.tone == tone && e.tick > from && e.tick <= r.tick)
                        .map(|e| e.text.clone())
                };
                let (what, tone, line) = if let Some((en, fr)) = turf(false) {
                    let line = tx(format!("Lost: {en}."), format!("Perdu : {fr}."));
                    (Sticker::Lost, Tone::Bad, Some(line))
                } else if let Some((en, fr)) = turf(true) {
                    let line = tx(format!("Taken: {en}."), format!("Pris : {fr}."));
                    (Sticker::Took, Tone::Good, Some(line))
                } else if let Some(line) = told(Tone::Bad) {
                    (Sticker::Bad, Tone::Bad, Some(line))
                } else if let Some(line) = told(Tone::Good) {
                    (Sticker::Good, Tone::Good, Some(line))
                } else {
                    (Sticker::Quiet, Tone::Plain, None)
                };
                Lived {
                    ago: week - r.week,
                    what,
                    tone,
                    cash: r.cash,
                    line,
                }
            })
            .collect()
    }

    /// The same for the last few years of an old life, from the paper's yearly pages.
    fn years_lived(&self) -> Vec<Lived> {
        let years = &self.life.years;
        (years[years.len().saturating_sub(4)..].iter())
            .filter(|y| y.year < self.life.year)
            .map(|y| {
                let (what, tone) = match y.corners {
                    ..0 => (Sticker::Lost, Tone::Bad),
                    0 => (Sticker::Quiet, Tone::Plain),
                    _ => (Sticker::Took, Tone::Good),
                };
                Lived {
                    ago: (self.life.year - y.year) as u64,
                    what,
                    tone,
                    cash: y.cash,
                    line: y.headlines.first().cloned(),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nemesis::{Coming, Nemesis};
    use crate::player::{CrewMember, Due, PEffect, Threat, Trait};
    use crate::turf::Intent;
    use crate::week::{Change, WeekReport};

    const WEEK: u64 = TICKS_PER_WEEK;

    /// A life in its first January, the opening already answered.
    fn world() -> World {
        let mut w = crate::starting_world(11).expect("data files are valid");
        w.join("p-calendar", "Rosa Vance", "", "philly")
            .expect("joins");
        w.players[0].situation = None;
        w
    }

    fn agenda(w: &World) -> Agenda {
        w.agenda(&w.players[0])
    }

    fn find(a: &Agenda, what: Sticker) -> Option<&Upcoming> {
        a.next.iter().find(|u| u.what == what)
    }

    /// Moves the clock to the first turn of a year without playing it.
    fn jump(w: &mut World, year: i32) {
        w.tick = new_year(year);
        let p = &mut w.players[0];
        p.life.year = year;
        p.life.stage = if year >= OLD_AGE_YEAR {
            Stage::LastChapter
        } else {
            Stage::Boss
        };
    }

    fn secret(due: u64, who: Option<&str>) -> Due {
        Due {
            due,
            effects: vec![PEffect::Cash(-500)],
            note: tx("Marcus sold you out", "Marcus t'a vendu"),
            tone: Tone::Bad,
            who: who.map(String::from),
        }
    }

    #[test]
    fn a_first_week_knows_the_end_of_childhood_and_the_birthday() {
        let a = agenda(&world());
        assert!(a.past.is_empty() && !a.yearly);
        // Ten weeks off is further than the calendar looks.
        assert!(find(&a, Sticker::GrownUp).is_none());
        let b = find(&a, Sticker::Birthday).expect("a birthday");
        assert_eq!((b.turns, date_at(b.tick).year, b.level), (53, 1981, 0));
        assert_eq!(b.name.en, "You turn 17");
        assert_eq!(
            date_at(find(&a, Sticker::Era).expect("an era").tick).year,
            1983
        );
        assert!(a.headline().is_none());

        let mut w = world();
        w.tick = 5 * WEEK;
        assert_eq!(
            agenda(&w).headline().map(|u| (u.what, u.turns)),
            Some((Sticker::GrownUp, 5))
        );
    }

    #[test]
    fn a_turn_is_counted_the_way_the_player_ends_weeks() {
        let page = |now| Page {
            now,
            yearly: false,
            next: Vec::new(),
        };
        assert_eq!(page(2 * WEEK).turns(3 * WEEK), 1);
        assert_eq!(page(2 * WEEK).turns(3 * WEEK + 1), 2);
        // Halfway through a week, the end of it is still one press away.
        assert_eq!(page(2 * WEEK + 9).turns(3 * WEEK), 1);
        assert_eq!(page(2 * WEEK).turns(WEEK), 1, "late is next");
    }

    #[test]
    fn a_danger_with_a_date_comes_first() {
        let mut w = world();
        let t = w.tick;
        let p = &mut w.players[0];
        p.settling = 1;
        p.threat = Some(Threat {
            kind: ThreatKind::Raid,
            due: t + 2 * WEEK,
        });
        let a = agenda(&w);
        let u = a.headline().expect("the judge");
        assert_eq!(
            (u.what, u.turns, u.level, &u.go),
            (Sticker::Judge, 2, 3, &Go::Street)
        );
        assert_eq!(
            a.next[0].what,
            Sticker::Corner,
            "the list itself goes by date"
        );

        w.players[0].threat = Some(Threat {
            kind: ThreatKind::Rivals,
            due: t + WEEK,
        });
        let a = agenda(&w);
        let u = find(&a, Sticker::Rivals).expect("the soldiers");
        assert!(
            !u.line.en.contains("{corner}") && u.line.en.contains("{rival}"),
            "{}",
            u.line.en
        );
    }

    #[test]
    fn the_calendar_keeps_the_dates_the_game_keeps() {
        let mut w = world();
        let at = w.tick + 3 * WEEK;
        w.players[0].threat = Some(Threat {
            kind: ThreatKind::Raid,
            due: at,
        });
        // A wall full of evidence, or there is nothing left of the warrant on the day.
        for turns in (1..=3).rev() {
            let u = agenda(&w);
            assert_eq!(find(&u, Sticker::Judge).map(|u| u.turns), Some(turns));
            w.players[0].situation = None;
            w.play_week("p-calendar").expect("plays");
        }
        assert!(w.players[0].threat.is_none() || w.players[0].threat_at_door());
    }

    #[test]
    fn what_the_player_cannot_know_is_only_a_question_mark() {
        let mut w = world();
        let t = w.tick;
        w.players[0].scheduled = vec![
            secret(t + 2 * WEEK, None),
            secret(t + 2 * WEEK - 3, None),
            secret(t + 4 * WEEK, Some("Marcus Pike")),
        ];
        let a = agenda(&w);
        let marks: Vec<_> = a.next.iter().filter(|u| u.sure == Sure::Unknown).collect();
        assert_eq!(
            marks.len(),
            1,
            "one a week, and nothing for someone who already left"
        );
        assert_eq!((marks[0].turns, marks[0].what), (2, Sticker::Unknown));
        let all = format!("{:?}", a.next);
        assert!(!all.contains("Marcus") && !all.contains("vendu") && !all.contains("500"));

        w.players[0]
            .crew
            .push(CrewMember::new("Marcus Pike", Trait::Greedy, 50));
        let a = agenda(&w);
        assert_eq!(a.next.iter().filter(|u| u.sure == Sure::Unknown).count(), 2);
    }

    #[test]
    fn an_old_choice_waits_its_turn() {
        let mut w = world();
        let e = &crate::echo::echoes()[0];
        let owed = |due| crate::Owed {
            flag: e.on.clone(),
            card: "stash".into(),
            pick: 0,
            made: 0,
            due,
        };
        w.players[0].life.echoes = vec![owed(0), owed(0)];
        w.players[0].life.echo_at = 0;
        let turns = |w: &World| -> Vec<u64> {
            let a = agenda(w);
            let marks = a.next.iter().filter(|u| u.what == Sticker::Unknown);
            marks.map(|u| u.turns).collect()
        };
        assert_eq!(
            turns(&w),
            [5],
            "five weeks between two, and the second is out of sight"
        );
        w.players[0].life.prison_until = Some(w.tick + 60 * WEEK);
        assert!(turns(&w).is_empty(), "nothing comes back while inside");
    }

    #[test]
    fn a_cell_shows_its_door_however_far() {
        let mut w = world();
        w.tick = 60 * WEEK;
        let p = &mut w.players[0];
        p.life.prison_until = Some(100 * WEEK);
        let mut n = Nemesis::new("table", "")
            .or_else(|| p.nemesis.clone())
            .expect("a rival");
        n.coming = Some(Coming {
            corner: crate::corners()[0].id.clone(),
            due: 61 * WEEK,
        });
        p.nemesis = Some(n);
        let a = agenda(&w);
        assert_eq!(
            a.headline().map(|u| (u.what, u.turns)),
            Some((Sticker::Gate, 40))
        );
        assert!(find(&a, Sticker::Foe).is_none());
        w.players[0].life.prison_until = None;
        let a = agenda(&w);
        let u = find(&a, Sticker::Foe).expect("a visit");
        assert_eq!(
            (u.turns, &u.go),
            (1, &Go::Corner(crate::corners()[0].id.clone()))
        );
        // They are here: the card says it, the calendar moves on.
        w.players[0].situation = Some(crate::nemesis::DOOR.into());
        assert!(find(&agenda(&w), Sticker::Foe).is_none());
    }

    #[test]
    fn the_crew_and_the_cities_are_in_it() {
        let mut w = world();
        let t = w.tick;
        w.intents.push(Intent {
            power: w.cities[1].owner.clone(),
            from: w.cities[1].id.clone(),
            city: w.cities[0].id.clone(),
            due: t + 2 * WEEK,
            stake: 100,
        });
        assert!(
            find(&agenda(&w), Sticker::Attack).is_none(),
            "not the player's city"
        );
        let city = w.cities[0].id.clone();
        let p = &mut w.players[0];
        p.empire.holds.push(crate::Hold {
            city,
            chief: None,
            policy: Default::default(),
            grip: 50,
            dug_in: false,
            income: 100,
            grown: Vec::new(),
        });
        let mut m = CrewMember::new("Ray Coles", Trait::Driver, 50);
        m.away = 3;
        p.crew = vec![m.clone()];
        m.name = "Dee Kim".into();
        (m.away, m.weak) = (0, 2);
        p.crew.push(m.clone());
        m.name = "Sal Moss".into();
        p.crew.push(m);
        let a = agenda(&w);
        assert_eq!(
            find(&a, Sticker::Attack).map(|u| (u.turns, u.level)),
            Some((2, 3))
        );
        assert_eq!(find(&a, Sticker::Home).map(|u| u.turns), Some(3));
        let mend = find(&a, Sticker::Mend).expect("two of them");
        assert_eq!(
            (mend.turns, &*mend.line.en),
            (2, "Healed by then: Dee, Sal.")
        );
    }

    #[test]
    fn each_week_behind_keeps_one_mark() {
        let mut w = world();
        w.tick = 3 * WEEK;
        let id = crate::corners()[0].id.clone();
        let report = |week: u64, changes| WeekReport {
            week,
            tick: week * WEEK,
            cash: 30,
            heat: 0,
            respect: 0,
            held: 1,
            take: 30,
            cut: 0,
            walked: 0,
            changes,
            goal: Text::default(),
        };
        let took = Change {
            corner: id.clone(),
            from: Holder::Open,
            to: Holder::You,
        };
        let p = &mut w.players[0];
        p.ledger.clear();
        p.weeks = vec![report(1, vec![took]), report(2, vec![]), report(3, vec![])];
        p.note(WEEK + 5, tx("A bad night", "Une sale nuit"), Tone::Bad);
        let past = agenda(&w).past;
        let marks: Vec<_> = past.iter().map(|l| (l.ago, l.what)).collect();
        assert_eq!(
            marks,
            [(3, Sticker::Took), (2, Sticker::Bad), (1, Sticker::Quiet)]
        );
    }

    #[test]
    fn old_age_counts_in_years() {
        let mut w = world();
        jump(&mut w, 2007);
        w.players[0].life.age = 43;
        let t = w.tick;
        w.players[0].scheduled = vec![secret(t + 60 * WEEK, None)];
        let a = agenda(&w);
        assert!(a.yearly);
        assert_eq!(
            find(&a, Sticker::Birthday).map(|u| (u.turns, &*u.name.en)),
            Some((1, "You turn 44"))
        );
        assert_eq!(find(&a, Sticker::Unknown).map(|u| u.turns), Some(1));
        assert!(find(&a, Sticker::Era).is_none());

        jump(&mut w, 2004);
        assert_eq!(
            find(&agenda(&w), Sticker::Era).map(|u| date_at(u.tick).year),
            Some(2005)
        );
    }

    #[test]
    fn a_life_that_is_over_has_nothing_ahead() {
        let mut w = world();
        w.players[0].life.ending = Some("cut_short".into());
        assert!(agenda(&w).next.is_empty());
    }

    #[test]
    fn a_save_from_before_all_this_opens_on_a_calendar() {
        let old = r#"(id: "p-old-save-1", name: "Rosa", nickname: "", city: "philly", cash: 40,
            heat: 5, respect: 0, standing: 0, hustle: 3, corners: 0, crew: [],
            flags: [], ledger: [], scheduled: [], situation: None, joined: 0,
            last_situation: 0, actions: 0)"#;
        let p: Player = ron::from_str(old).expect("an old save loads");
        let mut w = crate::starting_world(3).expect("data files are valid");
        w.tick = 100 * WEEK;
        let a = w.agenda(&p);
        assert!(find(&a, Sticker::Birthday).is_some() && a.past.is_empty());
    }

    #[test]
    fn the_moon_goes_round() {
        assert_eq!(
            moon_at(0),
            13,
            "New Year's Day 1980, a day before the full moon"
        );
        // The new moon of 6 January 2000.
        let tick = (NaiveDate::from_ymd_opt(2000, 1, 7).unwrap()
            - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
        .num_days() as u64
            * 24
            / 7
            + 1;
        assert!([0, 1, 29].contains(&moon_at(tick)), "{}", moon_at(tick));
    }

    #[test]
    fn starts_on_new_years_day_1980() {
        let d = date_at(0);
        assert_eq!(
            (d.week, d.year, d.month, d.day, d.weekday),
            (1, 1980, 1, 1, 1)
        );
    }

    #[test]
    fn one_real_day_is_one_week() {
        let d = date_at(TICKS_PER_WEEK);
        assert_eq!((d.week, d.month, d.day), (2, 1, 8));
    }

    #[test]
    fn eras_follow_the_calendar() {
        assert_eq!(era_at(0), Era::Vacuum);
        let ticks_to_1984 = 4 * 52 * TICKS_PER_WEEK + 2 * TICKS_PER_WEEK;
        assert_eq!(era_at(ticks_to_1984), Era::WhiteWave);
    }
}
