use crate::solutions::Solution;

pub struct Day02;

impl Solution for Day02 {
    fn part_one(&self, _input: &str) -> u64 {
        0
    }

    fn part_two(&self, _input: &str) -> u64 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_test() {
        assert_eq!(16, Day02.part_one("obbvb"));
        assert_eq!(11, Day02.part_one("roygbv"));
        assert_eq!(30, Day02.part_one("vbgyor"));
        assert_eq!(35, Day02.part_one("vvvvvv"));
    }
}
