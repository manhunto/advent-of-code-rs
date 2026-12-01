use crate::aoc::expected_result::ExpectedResult;
use crate::aoc::file_system::{read_input, read_output};
use crate::aoc::puzzle_day::PuzzleDay;
use crate::aoc::puzzle_part::PuzzlePart;
use crate::readme::update_day_row;
use crate::solutions::solution;
use anyhow::Context;
use std::fs;
use std::time::{Duration, Instant};

const README: &str = "readme.md";
const MIN_RUNS: usize = 3;
const MAX_RUNS: usize = 100;
const TARGET_TOTAL: Duration = Duration::from_secs(1);

struct Measurement {
    answer: String,
    median: Duration,
    runs: usize,
    solved: Option<bool>,
}

impl Measurement {
    fn status(&self) -> &str {
        match self.solved {
            Some(true) => "✅",
            Some(false) => "❌",
            None => "❔",
        }
    }

    fn solved_ms(&self) -> Option<f64> {
        (self.solved == Some(true)).then_some(self.median.as_secs_f64() * 1000.0)
    }
}

pub fn bench(puzzle_day: PuzzleDay, update_readme: bool) -> anyhow::Result<()> {
    let day_number = puzzle_day.day_number();
    let year = puzzle_day.year();
    let day = day_number.to_string();

    let input = read_input(&day, year).with_context(|| {
        format!(
            "Failed to read input. Download it first: cargo run -- -d{day_number} -y{year} input"
        )
    })?;
    let expected = read_output(&day, year);
    let solution = solution(puzzle_day);

    let part_one = measure(|| solution.part_one(&input), &expected, PuzzlePart::PartOne);
    print_measurement(1, &part_one);
    let part_two = measure(|| solution.part_two(&input), &expected, PuzzlePart::PartTwo);
    print_measurement(2, &part_two);

    if update_readme {
        let stars = [&part_one, &part_two]
            .iter()
            .filter(|m| m.solved == Some(true))
            .count() as u8;
        let readme = fs::read_to_string(README).context("Failed to read readme.md")?;
        let updated = update_day_row(
            &readme,
            year,
            day_number,
            stars,
            part_one.solved_ms(),
            part_two.solved_ms(),
        )?;
        fs::write(README, updated).context("Failed to write readme.md")?;
        println!("readme.md updated");
    }

    Ok(())
}

fn measure(solve: impl Fn() -> String, expected: &ExpectedResult, part: PuzzlePart) -> Measurement {
    let answer = solve();
    let mut durations = Vec::new();
    let mut total = Duration::ZERO;

    while durations.len() < MIN_RUNS || (total < TARGET_TOTAL && durations.len() < MAX_RUNS) {
        let start = Instant::now();
        let _ = solve();
        let elapsed = start.elapsed();
        total += elapsed;
        durations.push(elapsed);
    }

    let solved = expected.get_for_part(part).map(|value| value == answer);

    Measurement {
        answer,
        median: median(&mut durations),
        runs: durations.len(),
        solved,
    }
}

fn print_measurement(part: u8, m: &Measurement) {
    println!(
        "Part {part}: {} median {:.3}ms ({} runs) {}",
        m.answer,
        m.median.as_secs_f64() * 1000.0,
        m.runs,
        m.status()
    );
}

fn median(durations: &mut [Duration]) -> Duration {
    durations.sort();
    let mid = durations.len() / 2;

    if durations.len().is_multiple_of(2) {
        (durations[mid - 1] + durations[mid]) / 2
    } else {
        durations[mid]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_of_odd_and_even() {
        let ms = Duration::from_millis;

        assert_eq!(ms(2), median(&mut [ms(3), ms(1), ms(2)]));
        assert_eq!(ms(25), median(&mut [ms(40), ms(10), ms(20), ms(30)]));
    }
}
