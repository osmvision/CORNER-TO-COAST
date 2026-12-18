use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};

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

#[cfg(test)]
mod tests {
    use super::*;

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
