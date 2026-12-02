use crate::solutions::Solution;
use std::fmt::Display;

pub struct Day02;

impl Solution for Day02 {
    fn part_one(&self, _input: &str) -> impl Display {
        0
    }

    fn part_two(&self, _input: &str) -> impl Display {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"__EXAMPLE__"#;

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_test() {
        assert_eq!("__EXPECTED__", Day02.part_one(EXAMPLE).to_string());
    }
}
