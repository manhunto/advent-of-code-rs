use crate::aoc::day_number::DayNumber;
use crate::aoc::year::Year;
use anyhow::{Context, bail};

/// Sets the Solved stars and part timings of one day's row in the readme and re-aligns
/// that year's table.
pub fn update_day_row(
    readme: &str,
    year: Year,
    day: DayNumber,
    stars: u8,
    part_one_ms: Option<f64>,
    part_two_ms: Option<f64>,
) -> anyhow::Result<String> {
    let mut lines: Vec<String> = readme.split('\n').map(String::from).collect();

    let heading = format!("# {year}");
    let heading_index = lines
        .iter()
        .position(|line| *line == heading)
        .with_context(|| format!("No '{heading}' section in readme"))?;

    let table_start = lines
        .iter()
        .enumerate()
        .skip(heading_index + 1)
        .take_while(|(_, line)| !line.starts_with("# "))
        .find(|(_, line)| line.starts_with('|'))
        .map(|(i, _)| i)
        .with_context(|| format!("No table in '{heading}' section"))?;
    let table_end = lines[table_start..]
        .iter()
        .position(|line| !line.starts_with('|'))
        .map_or(lines.len(), |offset| table_start + offset);

    let mut table: Vec<Vec<String>> = lines[table_start..table_end]
        .iter()
        .map(|line| split_cells(line))
        .collect();

    let columns = table[0].len();
    if let Some(bad) = table.iter().position(|cells| cells.len() != columns) {
        bail!(
            "Malformed row in '{heading}' table: {}",
            lines[table_start + bad]
        );
    }

    let link = format!("(src/solutions/year{year}/day{day}.rs)");
    let Some(row) = table
        .iter_mut()
        .skip(2)
        .find(|cells| cells[0].contains(&link))
    else {
        bail!("No row for day {day} in '{heading}' table");
    };
    let format_ms = |ms: Option<f64>| ms.map_or(String::from("-"), |ms| format!("{ms:.3}"));
    row[1] = "⭐".repeat(usize::from(stars));
    row[2] = format_ms(part_one_ms);
    row[3] = format_ms(part_two_ms);

    let formatted = format_table(&table);
    lines.splice(table_start..table_end, formatted);

    Ok(lines.join("\n"))
}

fn split_cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

#[derive(Clone, Copy)]
enum Alignment {
    Left,
    Center,
    Right,
}

impl From<&str> for Alignment {
    fn from(separator: &str) -> Self {
        match (separator.starts_with(':'), separator.ends_with(':')) {
            (true, true) => Self::Center,
            (false, true) => Self::Right,
            _ => Self::Left,
        }
    }
}

fn format_table(table: &[Vec<String>]) -> Vec<String> {
    let alignments: Vec<Alignment> = table[1]
        .iter()
        .map(|s| Alignment::from(s.as_str()))
        .collect();
    let widths: Vec<usize> = (0..alignments.len())
        .map(|column| {
            table
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != 1)
                .map(|(_, row)| row[column].chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();

    table
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let cells: Vec<String> = row
                .iter()
                .zip(widths.iter().zip(&alignments))
                .map(|(cell, (&width, &alignment))| {
                    if i == 1 {
                        separator(width, alignment)
                    } else {
                        format!(" {} ", pad(cell, width, alignment))
                    }
                })
                .collect();

            format!("|{}|", cells.join("|"))
        })
        .collect()
}

fn separator(width: usize, alignment: Alignment) -> String {
    let dashes = "-".repeat(width);
    match alignment {
        Alignment::Left => format!("-{dashes}-"),
        Alignment::Center => format!(":{dashes}:"),
        Alignment::Right => format!("-{dashes}:"),
    }
}

fn pad(cell: &str, width: usize, alignment: Alignment) -> String {
    let missing = width.saturating_sub(cell.chars().count());
    let (left, right) = match alignment {
        Alignment::Left => (0, missing),
        Alignment::Center => (missing / 2, missing - missing / 2),
        Alignment::Right => (missing, 0),
    };

    format!("{}{cell}{}", " ".repeat(left), " ".repeat(right))
}

#[cfg(test)]
mod tests {
    use super::*;

    const README: &str = "# How to run

* run it

# 2025

| Day                                                       | Solved | Part 1 time (ms) | Part 2 time (ms) |
|-----------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 1: Secret Entrance](src/solutions/year2025/day01.rs) |   ⭐⭐   |            0.144 |            0.114 |
| [Day 2: Gift Shop](src/solutions/year2025/day02.rs)       |   ⭐⭐   |           65.103 |           81.719 |

# 2024

| Day                                                     | Solved | Part 1 time (ms) | Part 2 time (ms) |
|---------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 2: Red-Nosed Reports](src/solutions/year2024/day02.rs) |   ⭐⭐   |            0.508 |            0.853 |
";

    #[test]
    fn updates_times_and_stars() {
        let result = update_day_row(
            README,
            Year::Year2025,
            DayNumber::new(2),
            2,
            Some(1.5),
            Some(2.25),
        )
        .unwrap();

        assert!(result.contains(
            "| [Day 2: Gift Shop](src/solutions/year2025/day02.rs)       |   ⭐⭐   |            1.500 |            2.250 |"
        ));
        assert!(result.contains(
            "| [Day 1: Secret Entrance](src/solutions/year2025/day01.rs) |   ⭐⭐   |            0.144 |            0.114 |"
        ));
        assert!(result.contains("            0.508 |            0.853 |"));
        assert!(result.starts_with("# How to run\n\n* run it\n"));
    }

    #[test]
    fn unsolved_part_two_gets_dash() {
        let result = update_day_row(
            README,
            Year::Year2025,
            DayNumber::new(1),
            1,
            Some(0.2),
            None,
        )
        .unwrap();

        assert!(result.contains(
            "| [Day 1: Secret Entrance](src/solutions/year2025/day01.rs) |   ⭐    |            0.200 |                - |"
        ));
    }

    #[test]
    fn missing_row_is_error() {
        assert!(update_day_row(README, Year::Year2025, DayNumber::new(9), 2, None, None).is_err());
        assert!(update_day_row(README, Year::Year2016, DayNumber::new(1), 2, None, None).is_err());
    }

    #[test]
    fn malformed_row_is_error() {
        let broken = README.replace("|            0.508 |            0.853 |", "|");

        assert!(update_day_row(&broken, Year::Year2024, DayNumber::new(2), 2, None, None).is_err());
    }

    #[test]
    fn realigns_columns_after_longer_value() {
        let result = update_day_row(
            README,
            Year::Year2024,
            DayNumber::new(2),
            2,
            Some(12345.678),
            None,
        )
        .unwrap();

        assert!(result.contains(
            "| Day                                                         | Solved | Part 1 time (ms) | Part 2 time (ms) |"
        ));
        assert!(result.contains(
            "|-------------------------------------------------------------|:------:|-----------------:|-----------------:|"
        ));
        assert!(result.contains(
            "| [Day 2: Red-Nosed Reports](src/solutions/year2024/day02.rs) |   ⭐⭐   |        12345.678 |                - |"
        ));
    }
}
