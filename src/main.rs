#![allow(refining_impl_trait)]

extern crate core;

use crate::aoc::puzzle_day::PuzzleDay;
use crate::aoc::year::Year::Year2026;
use crate::commands::bench::bench;
use crate::commands::example::show_examples;
use crate::commands::input::download_input;
use crate::commands::output::download_output;
use crate::commands::solve::solve;
use aoc::day_number::DayNumber;
use aoc::puzzle_part::PuzzlePart;
use aoc::year::Year;
use clap::{Parser, Subcommand};
use dotenvy::dotenv;
use std::process::ExitCode;

mod aoc;
mod commands;
mod readme;
mod solutions;
mod utils;

const DEFAULT_CMD: Command = Command::Solve {
    submit_answer: None,
};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[clap(short, long)]
    #[arg(value_parser = clap::builder::ValueParser::new(parse_day), help = "A number between 1 and 25")]
    day: Option<u8>,
    #[clap(short, long)]
    year: Option<Year>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Run solver for given puzzle
    #[clap(short_flag = 's')]
    Solve {
        /// If provided it sends answer to AoC server for given part
        #[clap(short = 'a')]
        submit_answer: Option<PuzzlePart>,
    },
    /// Downloads and saves input for given puzzle
    #[clap(short_flag = 'i')]
    Input,
    /// Downloads and saves answers for given or if day wasn't provided it fetches for whole year
    #[clap(short_flag = 'o')]
    Output {
        #[arg(short, long, help = "Force download even if exists")]
        force: bool,
    },
    /// Measures median run time of both parts; optionally writes stars and timings into readme
    #[clap(short_flag = 'b')]
    Bench {
        #[arg(long, help = "Write stars and timings into readme.md")]
        readme: bool,
    },
    /// Caches the puzzle page locally and prints its example blocks and emphasized values
    #[clap(short_flag = 'e')]
    Example {
        #[arg(
            short,
            long,
            help = "Download the puzzle page again (e.g. after part one is solved)"
        )]
        refresh: bool,
    },
}

fn parse_day(s: &str) -> Result<u8, String> {
    match s.parse::<u8>() {
        Ok(n) if (1..=25).contains(&n) => Ok(n),
        Ok(_) => Err("The number must be between 1 and 25.".to_string()),
        Err(_) => Err("Invalid number provided.".to_string()),
    }
}

fn main() -> ExitCode {
    dotenv().ok();

    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<()> {
    let command = cli.command.unwrap_or(DEFAULT_CMD);
    let day_number_option = cli.day.map(DayNumber::new);
    let day_number = day_number_option.unwrap_or(DayNumber::new(1));
    let year = cli.year.unwrap_or(Year2026);

    let puzzle_day = PuzzleDay::new(day_number, year).map_err(anyhow::Error::msg)?;

    match command {
        Command::Solve { submit_answer } => {
            println!("=== Day {} in {} ===", day_number, year);
            solve(puzzle_day, submit_answer)
        }
        Command::Input => {
            println!("=== Day {} in {} ===", day_number, year);
            download_input(puzzle_day)
        }
        Command::Output { force } => download_output(day_number_option, year, force),
        Command::Bench { readme } => {
            println!("=== Day {} in {} ===", day_number, year);
            bench(puzzle_day, readme)
        }
        Command::Example { refresh } => {
            println!("=== Day {} in {} ===", day_number, year);
            show_examples(puzzle_day, refresh)
        }
    }
}
