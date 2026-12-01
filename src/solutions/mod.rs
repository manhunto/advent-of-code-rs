use crate::aoc::puzzle_day::PuzzleDay;
use crate::aoc::puzzle_part::PuzzlePart;
use crate::aoc::year::Year;
use anyhow::anyhow;
use std::fmt::Display;

mod year2015;
mod year2016;
mod year2023;
mod year2024;
mod year2025;
mod year2026;

pub trait Solution {
    fn part_one(&self, input: &str) -> impl Display;
    fn part_two(&self, input: &str) -> impl Display;
}

pub trait Answers {
    fn answer(&self, part: PuzzlePart, input: &str) -> String;
}

impl<S: Solution> Answers for S {
    fn answer(&self, part: PuzzlePart, input: &str) -> String {
        match part {
            PuzzlePart::PartOne => self.part_one(input).to_string(),
            PuzzlePart::PartTwo => self.part_two(input).to_string(),
        }
    }
}

pub fn solution(puzzle_day: &PuzzleDay) -> anyhow::Result<Box<dyn Answers>> {
    let i: u8 = puzzle_day.day_number().into();

    Ok(match puzzle_day.year() {
        Year::Year2026 => match i {
            1 => Box::new(year2026::day01::Day01),
            _ => return Err(not_scaffolded(puzzle_day)),
        },
        Year::Year2025 => match i {
            1 => Box::new(year2025::day01::Day01),
            2 => Box::new(year2025::day02::Day02),
            3 => Box::new(year2025::day03::Day03),
            4 => Box::new(year2025::day04::Day04),
            5 => Box::new(year2025::day05::Day05),
            6 => Box::new(year2025::day06::Day06),
            7 => Box::new(year2025::day07::Day07),
            8 => Box::new(year2025::day08::Day08::default()),
            9 => Box::new(year2025::day09::Day09),
            10 => Box::new(year2025::day10::Day10),
            11 => Box::new(year2025::day11::Day11),
            _ => return Err(not_scaffolded(puzzle_day)),
        },
        Year::Year2024 => match i {
            1 => Box::new(year2024::day01::Day01),
            2 => Box::new(year2024::day02::Day02),
            3 => Box::new(year2024::day03::Day03),
            4 => Box::new(year2024::day04::Day04),
            5 => Box::new(year2024::day05::Day05),
            6 => Box::new(year2024::day06::Day06),
            7 => Box::new(year2024::day07::Day07),
            8 => Box::new(year2024::day08::Day08),
            9 => Box::new(year2024::day09::Day09),
            10 => Box::new(year2024::day10::Day10),
            11 => Box::new(year2024::day11::Day11),
            12 => Box::new(year2024::day12::Day12),
            13 => Box::new(year2024::day13::Day13),
            14 => Box::new(year2024::day14::Day14::default()),
            15 => Box::new(year2024::day15::Day15),
            16 => Box::new(year2024::day16::Day16),
            17 => Box::new(year2024::day17::Day17),
            18 => Box::new(year2024::day18::Day18::default()),
            19 => Box::new(year2024::day19::Day19),
            20 => Box::new(year2024::day20::Day20),
            21 => Box::new(year2024::day21::Day21),
            22 => Box::new(year2024::day22::Day22),
            23 => Box::new(year2024::day23::Day23),
            24 => Box::new(year2024::day24::Day24),
            25 => Box::new(year2024::day25::Day25),
            _ => return Err(not_scaffolded(puzzle_day)),
        },
        Year::Year2023 => match i {
            1 => Box::new(year2023::day01::Day01),
            2 => Box::new(year2023::day02::Day02),
            3 => Box::new(year2023::day03::Day03),
            4 => Box::new(year2023::day04::Day04),
            5 => Box::new(year2023::day05::Day05),
            6 => Box::new(year2023::day06::Day06),
            7 => Box::new(year2023::day07::Day07),
            8 => Box::new(year2023::day08::Day08),
            9 => Box::new(year2023::day09::Day09),
            10 => Box::new(year2023::day10::Day10),
            11 => Box::new(year2023::day11::Day11),
            12 => Box::new(year2023::day12::Day12),
            13 => Box::new(year2023::day13::Day13),
            14 => Box::new(year2023::day14::Day14),
            15 => Box::new(year2023::day15::Day15),
            16 => Box::new(year2023::day16::Day16),
            17 => Box::new(year2023::day17::Day17),
            18 => Box::new(year2023::day18::Day18),
            19 => Box::new(year2023::day19::Day19),
            20 => Box::new(year2023::day20::Day20),
            21 => Box::new(year2023::day21::Day21),
            22 => Box::new(year2023::day22::Day22),
            23 => Box::new(year2023::day23::Day23),
            24 => Box::new(year2023::day24::Day24),
            25 => Box::new(year2023::day25::Day25),
            _ => return Err(not_scaffolded(puzzle_day)),
        },
        Year::Year2016 => match i {
            1 => Box::new(year2016::day01::Day01),
            2 => Box::new(year2016::day02::Day02),
            3 => Box::new(year2016::day03::Day03),
            4 => Box::new(year2016::day04::Day04),
            5 => Box::new(year2016::day05::Day05),
            6 => Box::new(year2016::day06::Day06),
            7 => Box::new(year2016::day07::Day07),
            8 => Box::new(year2016::day08::Day08::default()),
            9 => Box::new(year2016::day09::Day09),
            10 => Box::new(year2016::day10::Day10::default()),
            11 => Box::new(year2016::day11::Day11),
            12 => Box::new(year2016::day12::Day12),
            13 => Box::new(year2016::day13::Day13::default()),
            14 => Box::new(year2016::day14::Day14),
            _ => return Err(not_scaffolded(puzzle_day)),
        },
        Year::Year2015 => match i {
            1 => Box::new(year2015::day01::Day01),
            2 => Box::new(year2015::day02::Day02),
            3 => Box::new(year2015::day03::Day03),
            4 => Box::new(year2015::day04::Day04),
            5 => Box::new(year2015::day05::Day05),
            6 => Box::new(year2015::day06::Day06),
            7 => Box::new(year2015::day07::Day07),
            8 => Box::new(year2015::day08::Day08),
            9 => Box::new(year2015::day09::Day09),
            10 => Box::new(year2015::day10::Day10),
            11 => Box::new(year2015::day11::Day11),
            12 => Box::new(year2015::day12::Day12),
            13 => Box::new(year2015::day13::Day13),
            14 => Box::new(year2015::day14::Day14),
            15 => Box::new(year2015::day15::Day15),
            16 => Box::new(year2015::day16::Day16),
            17 => Box::new(year2015::day17::Day17::default()),
            18 => Box::new(year2015::day18::Day18::default()),
            19 => Box::new(year2015::day19::Day19),
            20 => Box::new(year2015::day20::Day20),
            21 => Box::new(year2015::day21::Day21),
            22 => Box::new(year2015::day22::Day22),
            23 => Box::new(year2015::day23::Day23),
            24 => Box::new(year2015::day24::Day24),
            25 => Box::new(year2015::day25::Day25),
            _ => return Err(not_scaffolded(puzzle_day)),
        },
    })
}

fn not_scaffolded(puzzle_day: &PuzzleDay) -> anyhow::Error {
    let day: u8 = puzzle_day.day_number().into();
    let year = puzzle_day.year();

    anyhow!("Day {day}/{year} has no solution file yet. Scaffold it with: /new-day {day} {year}")
}
