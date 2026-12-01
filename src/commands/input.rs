use crate::aoc::client;
use crate::aoc::file_system::{read_input, write_input};
use crate::aoc::puzzle_day::PuzzleDay;
use anyhow::Context;

pub fn download_input(puzzle_day: PuzzleDay) -> anyhow::Result<()> {
    let day_number = puzzle_day.day_number();
    let year = puzzle_day.year();

    let input = read_input(day_number.to_string().as_str(), year);

    match input {
        Ok(_) => println!("Input already exists."),
        Err(_) => {
            println!("Downloading...");
            let client = client(day_number, year)?;
            if !client.day_unlocked() {
                println!("Day not unlocked yet.");
                return Ok(());
            }

            let input = client.get_input().context(
                "Failed to download input. Is the session cookie valid? Run: task session",
            )?;

            write_input(&day_number.to_string(), year, &input).context("Failed to save input")?;

            println!("Input downloaded");
        }
    }

    Ok(())
}
