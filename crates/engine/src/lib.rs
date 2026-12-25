mod almost;
mod backroom;
mod board;
mod book;
pub mod calendar;
mod campaign;
mod crew;
mod difficulty;
mod echo;
mod empire;
mod heist;
mod hood;
mod identity;
mod jobs;
mod law;
mod legacy;
mod life;
mod money;
mod nemesis;
mod night;
mod opening;
mod play;
mod player;
mod powers;
mod progress;
mod reach;
mod rng;
mod runs;
mod stakeout;
mod street;
mod turf;
mod week;
mod world;

pub use almost::{Almost, GoalKind};
pub use backroom::{Souvenir, Thing, things};
pub use board::{Board, Leaderboard, Rank};
pub use book::{BookSet, Page, book_sets, page, pages};
pub use calendar::{
    AHEAD, Agenda, Era, GameDate, Go, Lived, Sticker, Sure, TICKS_PER_WEEK, Upcoming, date_at,
    era_at, moon_at, real_day,
};
pub use campaign::{
    AWAY_COOL, AWAY_HEAL, AWAY_TAKE, CHILDHOOD_WEEKS, COMING_OF_AGE, COOLDOWN_WEEKS, Child,
    FALLBACK_EARLY_ENDING, FALLBACK_ENDING, Fall, Forebear, HEIR_MIN_AGE, HURT_HEALTH, Headline,
    HeirKind, LIFE_SENTENCE_WEEKS, Life, OLD_AGE_DEATH, OLD_AGE_YEAR, OLDEST, PANIC_NERVE, Regent,
    START_AGE, START_YEAR, Skip, Succession, WeekAway, YearMark, YearReport, ending, stage_goal,
    stage_name,
};
pub use crew::{Down, Level, TEAM, TEAM_GONE, TEAM_HURT, TEAM_JAIL};
pub use difficulty::Difficulty;
pub use echo::{Echo, Owed, echoes};
pub use empire::{
    COAST_TO_COAST, Empire, FRONT_START, Forecast, GRIP_LOW, Hold, Order, Pact, Plan, Policy,
    Reason, SHAKY, Table, WAR_HUSTLE, War, YOU, next_door,
};
pub use heist::Job as HeistJob;
pub use hood::{
    Approach, Blocker, Corner, District, Holder, Odds, PUSHBACK, SCOUT_BONUS, Spot, TAKE_COST,
    Upgrade, corner, corners, districts,
};
pub use identity::{Background, Gender, Identity, PORTRAITS, Temperament, gendered};
pub use jobs::{JOB_SLOTS, Job, JobKind};
pub use law::{
    Answer, BREAK_IN, CASE_DOOR, COLD, CaseFile, Clue, Cop, Evidence, Inside, TOO_HOT, Way,
    parse_case,
};
pub use legacy::{FrontPage, Keepsake, Wall, ending_hint, keepsake, keepsakes};
pub use life::{Ending, endings, life_events, scene};
pub use money::{DOCTOR_COST, FRONT_COST, LAWYER_COST, SAFEHOUSE_COST, SCOUT_COST, Spend};
pub use nemesis::{
    Deed, FOE_WEAK, Feud, FoeEffect, FoeMove, FoeOption, Nemesis, RivalBeat, foe_boss, foe_cards,
};
pub use night::{NIGHT_EVERY, NIGHTS_MAX};
pub use opening::{GANG_CARD, GANG_COLORS, Gang, Lost, Scene};
pub use play::{Answers, Game, Mate, Opening, Outcome, Played, Someone};
pub use player::{
    Act, CARRY_MAX, Choice, CrewMember, Entry, FIRST_NIGHT, GameError, HUSTLE_MAX, Player,
    RAID_DOOR, RIVALS_DOOR, Rung, Situation, Stage, Stat, Threat, ThreatKind, Tone, Trait,
    situation, situations, valid_id,
};
pub use powers::{Path, StreetPower, Theme, powers_at, street_power, street_powers};
pub use progress::{
    Event, EventKind, Perk, Recap, SHIFT_CAP, ShiftPreview, Snapshot, Title, level_for, title,
    titles,
};
pub use reach::Reach;
pub use runs::{
    Good, Haul, Landing, Rumour, RunPlan, RunQuote, Runs, SHARE, Stop, Trouble, good, goods,
};
pub use stakeout::parse_watch;
pub use street::{
    BOSS_ROOM, Door, HIT_COST, Racket, StreetOdds, Trade, boss_room, parse_spot, spot_name, spots,
    trade_of,
};
pub use turf::{Intent, News, WARNING_TICKS, WorldEvent};
pub use week::{Change, WeekMark, WeekReport};
pub use world::{
    City, Consequence, DataError, Effect, LedgerEntry, MAX_PLAYERS, Pattern, Personality, Power,
    Text, TickReport, World, state_owner,
};

pub const POWERS_RON: &str = include_str!("../../../data/factions.ron");
pub const CITIES_RON: &str = include_str!("../../../data/cities.ron");

pub fn starting_world(seed: u64) -> Result<World, DataError> {
    World::from_data(seed, POWERS_RON, CITIES_RON)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATES: [&str; 51] = [
        "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "DC", "FL", "GA", "HI", "ID", "IL", "IN",
        "IA", "KS", "KY", "LA", "ME", "MD", "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV", "NH",
        "NJ", "NM", "NY", "NC", "ND", "OH", "OK", "OR", "PA", "RI", "SC", "SD", "TN", "TX", "UT",
        "VT", "VA", "WA", "WV", "WI", "WY",
    ];

    #[test]
    fn data_files_load_and_cover_every_state_once() {
        let w = starting_world(1).unwrap();
        assert_eq!(w.powers.len(), 16);
        for s in STATES {
            let homes = w
                .powers
                .iter()
                .filter(|p| p.home_states.iter().any(|h| h == s))
                .count();
            assert_eq!(homes, 1, "{s} must have exactly one home power");
        }
        assert!(w.cities.len() >= 40);
    }

    #[test]
    fn same_seed_same_world() {
        let mut a = starting_world(42).unwrap();
        let mut b = starting_world(42).unwrap();
        for _ in 0..100 {
            a.tick();
            b.tick();
        }
        assert_eq!(a, b);

        let mut c = starting_world(7).unwrap();
        for _ in 0..100 {
            c.tick();
        }
        assert_ne!(a.powers, c.powers);
    }

    #[test]
    fn catch_up_matches_ticking_one_by_one() {
        let mut a = starting_world(3).unwrap();
        let mut b = starting_world(3).unwrap();
        for _ in 0..50 {
            a.tick();
        }
        assert_eq!(b.catch_up(50), 50);
        assert_eq!(a, b);
    }

    #[test]
    fn consequences_come_due_on_their_tick() {
        let mut w = starting_world(5).unwrap();
        let city = w.cities[0].id.clone();
        w.schedule(
            3,
            Effect::Heat {
                city: city.clone(),
                amount: 40,
            },
            "Brody remembers.",
        );
        w.tick();
        w.tick();
        assert!(w.ledger.is_empty());
        w.tick();
        assert_eq!(w.ledger.len(), 1);
        assert!(w.cities[0].heat >= 39);
        assert!(w.scheduled.is_empty());
    }

    #[test]
    fn state_color_follows_city_majority_then_home() {
        let mut w = starting_world(1).unwrap();
        assert_eq!(w.state_owner("WY").unwrap().id, "horse");
        for c in w.cities.iter_mut().filter(|c| c.state == "PA") {
            c.owner = "saints".into();
        }
        assert_eq!(w.state_owner("PA").unwrap().id, "saints");
    }

    const ID: &str = "player-test-0001";

    fn joined() -> World {
        let mut w = starting_world(9).unwrap();
        w.join(ID, "Kid", "Moreau", "philly").unwrap();
        w
    }

    #[test]
    fn situation_catalog_is_consistent() {
        for s in situations() {
            assert!(!s.title.en.is_empty() && !s.title.fr.is_empty(), "{}", s.id);
            assert!(!s.body.fr.is_empty() && !s.choices.is_empty(), "{}", s.id);
            for c in &s.choices {
                assert!(
                    !c.result.fr.is_empty() && !c.label.fr.is_empty(),
                    "{}",
                    s.id
                );
                if let Some(n) = &c.next {
                    assert!(situation(n).is_some(), "{} points to missing {n}", s.id);
                }
            }
        }
        assert!(situation("stash").is_some());
    }

    #[test]
    fn claim_moves_a_character_once() {
        let mut w = starting_world(7).unwrap();
        w.join("browser-id-123", "Ray", "", "philly").unwrap();
        assert!(w.claim("browser-id-123", "u-account-1"));
        assert!(w.player("browser-id-123").is_none());
        assert!(w.player("u-account-1").is_some());
        w.join("browser-id-456", "Lu", "", "philly").unwrap();
        assert!(!w.claim("browser-id-456", "u-account-1"));
        assert!(!w.claim("missing-id-000", "u-account-2"));
    }

    #[test]
    fn join_checks_name_and_city() {
        let mut w = starting_world(1).unwrap();
        assert_eq!(
            w.join("short", "A", "", "philly").unwrap_err(),
            GameError::BadName
        );
        assert_eq!(
            w.join(ID, " ", "", "philly").unwrap_err(),
            GameError::BadName
        );
        assert_eq!(
            w.join("bad id with spaces", "Ray", "", "philly")
                .unwrap_err(),
            GameError::BadName
        );
        assert_eq!(
            w.join(&"x".repeat(65), "Ray", "", "philly").unwrap_err(),
            GameError::BadName
        );
        assert_eq!(
            w.join(ID, "Kid", "", "atlantis").unwrap_err(),
            GameError::UnknownCity
        );
        w.join(ID, "Kid", "", "philly").unwrap();
        w.join(ID, "Someone else", "", "nyc").unwrap();
        assert_eq!(w.players.len(), 1);
        assert_eq!(w.player(ID).unwrap().city, "philly");
    }

    #[test]
    fn first_night_then_hustle() {
        let mut w = joined();
        assert_eq!(
            w.act(ID, Act::Dice).unwrap_err(),
            GameError::FirstNightFirst
        );
        assert_eq!(
            w.choose(ID, "stash", 0).unwrap_err(),
            GameError::NotYourSituation
        );
        crate::opening::play_through(&mut w, ID);
        let p = w.player(ID).unwrap();
        assert_eq!(p.crew.len(), 2);
        assert!(p.situation.is_none());
        assert!(p.ledger.len() >= FIRST_NIGHT.len());
        let cash = p.cash;
        w.act(ID, Act::Dice).unwrap();
        assert_ne!(w.player(ID).unwrap().cash, cash);
    }

    #[test]
    fn identity_shapes_the_start_and_the_words() {
        let mut w = starting_world(9).unwrap();
        let me = Identity::parse("woman", "p-katrin", "juvie", "careful").unwrap();
        w.join_as(ID, "Rosa", "", "philly", me, Difficulty::Hard)
            .unwrap();
        let p = w.player(ID).unwrap();
        assert_eq!((p.respect, p.heat), (6, 13));
        assert_eq!(p.identity.portrait, "p-katrin");
        crate::opening::play_through(&mut w, ID);
        let heat = w.player(ID).unwrap().heat;
        w.act(ID, Act::LayLow).unwrap();
        let p = w.player(ID).unwrap();
        assert_eq!(p.heat, heat.saturating_sub(18));
        assert!(
            p.ledger
                .last()
                .unwrap()
                .text
                .fr
                .starts_with("Tu es restée loin")
        );
    }

    #[test]
    fn hustle_runs_out_and_refills_on_ticks() {
        let mut w = joined();
        crate::opening::play_through(&mut w, ID);
        while w.player(ID).unwrap().hustle > 0 {
            w.act(ID, Act::LayLow).unwrap();
        }
        assert_eq!(w.act(ID, Act::LayLow).unwrap_err(), GameError::NoHustle);
        w.tick();
        assert!(w.act(ID, Act::LayLow).is_ok());
    }

    #[test]
    fn choices_come_back_later() {
        let mut w = joined();
        crate::opening::play_through(&mut w, ID);
        for _ in 0..crate::TICKS_PER_WEEK * 7 {
            w.tick();
        }
        let p = w.player(ID).unwrap();
        assert!(
            p.ledger
                .iter()
                .any(|e| e.text.en.contains("came for the coffee can"))
        );
    }
}
