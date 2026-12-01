use crate::aoc::puzzle_part::PuzzlePart;

/// Rejected answers are stored one per line as `<part number>\t<answer>`.
pub fn is_known_invalid(content: &str, part: &PuzzlePart, answer: &str) -> bool {
    let line = line_for(part, answer);

    content.lines().any(|l| l == line)
}

pub fn record_invalid(content: &str, part: &PuzzlePart, answer: &str) -> String {
    if is_known_invalid(content, part, answer) {
        return content.to_string();
    }

    format!("{content}{}\n", line_for(part, answer))
}

fn line_for(part: &PuzzlePart, answer: &str) -> String {
    let number = match part {
        PuzzlePart::PartOne => 1,
        PuzzlePart::PartTwo => 2,
    };

    format!("{number}\t{answer}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_invalid_matches_same_part_only() {
        let content = "1\t42\n";

        assert!(is_known_invalid(content, &PuzzlePart::PartOne, "42"));
        assert!(!is_known_invalid(content, &PuzzlePart::PartTwo, "42"));
        assert!(!is_known_invalid(content, &PuzzlePart::PartOne, "43"));
    }

    #[test]
    fn record_appends_line() {
        assert_eq!("1\t42\n", record_invalid("", &PuzzlePart::PartOne, "42"));
        assert_eq!(
            "1\t42\n2\t7\n",
            record_invalid("1\t42\n", &PuzzlePart::PartTwo, "7")
        );
        assert_eq!(
            "1\t42\n",
            record_invalid("1\t42\n", &PuzzlePart::PartOne, "42")
        );
    }
}
