use crate::aoc::client;
use crate::aoc::file_system::{read_input, write_input};
use crate::aoc::puzzle_day::PuzzleDay;
use anyhow::{Context, bail};

pub fn download_input(puzzle_day: PuzzleDay) -> anyhow::Result<()> {
    if read_saved_input(&puzzle_day).is_ok() {
        println!("Input already exists.");

        return Ok(());
    }

    fetch_input(&puzzle_day)?;
    println!("Input downloaded");

    Ok(())
}

pub fn read_or_fetch_input(puzzle_day: &PuzzleDay) -> anyhow::Result<String> {
    if let Ok(input) = read_saved_input(puzzle_day) {
        return Ok(input);
    }

    println!("No input saved yet, downloading it once...");
    fetch_input(puzzle_day)
}

fn read_saved_input(puzzle_day: &PuzzleDay) -> std::io::Result<String> {
    read_input(&puzzle_day.day_number().to_string(), puzzle_day.year())
}

fn fetch_input(puzzle_day: &PuzzleDay) -> anyhow::Result<String> {
    let day_number = puzzle_day.day_number();
    let year = puzzle_day.year();

    let client = client(day_number, year)?;
    if !client.day_unlocked() {
        bail!("Day {day_number}/{year} is not unlocked yet");
    }

    let input = client
        .get_input()
        .context("Failed to download input. Is the session cookie valid? Run: task session")?;

    write_input(&day_number.to_string(), year, &input).context("Failed to save input")?;

    Ok(input)
}
