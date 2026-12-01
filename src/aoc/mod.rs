pub mod day_number;
pub mod expected_result;
pub mod file_system;
pub mod invalid_answers;
pub mod puzzle_day;
pub mod puzzle_part;
pub mod year;

use anyhow::Context;
use aoc_client::AocClient;
use day_number::DayNumber;
use year::Year;

pub fn client(day_number: DayNumber, year: Year) -> anyhow::Result<AocClient> {
    let session = std::env::var("SESSION_COOKIE_ENV_VAR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .context("SESSION_COOKIE_ENV_VAR not set. Run: task session")?;

    let client = AocClient::builder()
        .session_cookie(session)?
        .year(year as i32)?
        .day(u32::from(day_number))?
        .build()?;

    Ok(client)
}
