use crate::aoc::day_number::DayNumber;
use crate::aoc::year::Year;
use crate::aoc::year::Year::Year2025;
use chrono::{DateTime, Datelike, FixedOffset, Utc};
use std::ops::RangeInclusive;

const AOC_UTC_OFFSET_SECONDS: i32 = -5 * 3600;

pub struct PuzzleDay {
    day_number: DayNumber,
    year: Year,
}

impl PuzzleDay {
    pub fn new(day_number: DayNumber, year: Year) -> Result<Self, String> {
        let day_value = day_number.value();

        let range = Self::day_range_for_year(year);

        if !range.contains(&day_value) {
            return Err(format!(
                "Day number must be between {} and {}. But was: {}",
                range.start(),
                range.end(),
                day_value
            ));
        }

        Ok(PuzzleDay { day_number, year })
    }

    pub fn today(now: DateTime<Utc>) -> Result<Self, String> {
        let aoc_time = FixedOffset::east_opt(AOC_UTC_OFFSET_SECONDS).unwrap();
        let today = now.with_timezone(&aoc_time);

        if today.month() != 12 {
            return Self::new(DayNumber::new(1), Year::try_from(today.year() - 1)?);
        }

        let year = Year::try_from(today.year())?;
        let last_day = *Self::day_range_for_year(year).end();
        let day = (today.day() as u8).min(last_day);

        Self::new(DayNumber::new(day), year)
    }

    pub fn day_number(&self) -> DayNumber {
        self.day_number
    }

    pub fn year(&self) -> Year {
        self.year
    }

    pub fn all_for_year(year: Year) -> Vec<PuzzleDay> {
        Self::day_range_for_year(year)
            .map(|day| PuzzleDay::new(DayNumber::try_from(day).unwrap(), year).unwrap())
            .collect()
    }

    fn day_range_for_year(year: Year) -> RangeInclusive<u8> {
        if year < Year2025 {
            return 1..=25;
        }

        1..=12
    }
}

#[cfg(test)]
mod tests {
    use crate::aoc::day_number::DayNumber;
    use crate::aoc::puzzle_day::PuzzleDay;
    use crate::aoc::year::Year;
    use crate::aoc::year::Year::{Year2023, Year2024, Year2025, Year2026};
    use chrono::{DateTime, Utc};

    fn today(utc: &str) -> (u8, Year) {
        let now = utc.parse::<DateTime<Utc>>().unwrap();
        let puzzle_day = PuzzleDay::today(now).unwrap();

        (puzzle_day.day_number().value(), puzzle_day.year())
    }

    #[test]
    fn construct_test() {
        assert!(PuzzleDay::new(DayNumber::new(1), Year2024).is_ok());
        assert!(PuzzleDay::new(DayNumber::new(2), Year2024).is_ok());
        assert!(PuzzleDay::new(DayNumber::new(25), Year2024).is_ok());
        assert!(PuzzleDay::new(DayNumber::new(25), Year2023).is_ok());
        assert!(PuzzleDay::new(DayNumber::new(26), Year2024).is_err());

        assert!(PuzzleDay::new(DayNumber::new(12), Year2025).is_ok());
        assert!(PuzzleDay::new(DayNumber::new(13), Year2025).is_err());
    }

    #[test]
    fn today_in_december_follows_aoc_time() {
        assert_eq!((3, Year2026), today("2026-12-03T05:00:00Z"));
        assert_eq!((2, Year2026), today("2026-12-03T04:59:59Z"));
    }

    #[test]
    fn today_after_the_last_puzzle_is_the_last_day() {
        assert_eq!((12, Year2025), today("2025-12-20T12:00:00Z"));
    }

    #[test]
    fn today_outside_december_is_day_one_of_last_year() {
        assert_eq!((1, Year2025), today("2026-06-15T12:00:00Z"));
        assert_eq!((1, Year2025), today("2026-12-01T04:00:00Z"));
    }

    #[test]
    fn today_in_unsupported_year_fails() {
        let now = "2030-12-01T12:00:00Z".parse::<DateTime<Utc>>().unwrap();

        assert!(PuzzleDay::today(now).is_err());
    }
}
