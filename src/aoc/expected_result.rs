use crate::aoc::puzzle_part::PuzzlePart;

#[derive(Debug, Clone, PartialEq)]
pub struct ExpectedResult {
    part_one_result: Option<String>,
    part_two_result: Option<String>,
}

impl From<String> for ExpectedResult {
    fn from(value: String) -> Self {
        let expected: Vec<String> = value.lines().map(|s| s.to_string()).collect();

        if expected.len() > 2 {
            panic!("Expected max 2 lines, got {}", expected.len())
        }

        let non_empty = |line: Option<&String>| line.filter(|s| !s.is_empty()).cloned();
        let part_one_result = non_empty(expected.first());
        let part_two_result = non_empty(expected.get(1));

        Self {
            part_one_result,
            part_two_result,
        }
    }
}

impl From<Vec<String>> for ExpectedResult {
    fn from(value: Vec<String>) -> Self {
        ExpectedResult::from(value.join("\n"))
    }
}

impl From<ExpectedResult> for String {
    fn from(value: ExpectedResult) -> Self {
        match (value.part_one_result, value.part_two_result) {
            (one, Some(two)) => format!("{}\n{two}", one.unwrap_or_default()),
            (Some(one), None) => one,
            (None, None) => String::new(),
        }
    }
}

impl ExpectedResult {
    pub fn get_for_part(&self, part: PuzzlePart) -> Option<String> {
        match part {
            PuzzlePart::PartOne => self.part_one_result.clone(),
            PuzzlePart::PartTwo => self.part_two_result.clone(),
        }
    }

    pub fn with_part(self, part: PuzzlePart, answer: &str) -> Self {
        let answer = Some(answer.to_string());

        match part {
            PuzzlePart::PartOne => Self {
                part_one_result: answer,
                ..self
            },
            PuzzlePart::PartTwo => Self {
                part_two_result: answer,
                ..self
            },
        }
    }

    pub fn is_empty(&self) -> bool {
        self.part_one_result.is_none() && self.part_two_result.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_part_sets_answer() {
        let result = ExpectedResult::from(String::new()).with_part(PuzzlePart::PartOne, "42");

        assert_eq!(
            Some(String::from("42")),
            result.get_for_part(PuzzlePart::PartOne)
        );
        assert_eq!("42", String::from(result));
    }

    #[test]
    fn part_two_without_part_one_keeps_its_line() {
        let result = ExpectedResult::from(String::new()).with_part(PuzzlePart::PartTwo, "7");
        let serialized = String::from(result);

        assert_eq!("\n7", serialized);

        let parsed = ExpectedResult::from(serialized);
        assert_eq!(None, parsed.get_for_part(PuzzlePart::PartOne));
        assert_eq!(
            Some(String::from("7")),
            parsed.get_for_part(PuzzlePart::PartTwo)
        );
    }
}
