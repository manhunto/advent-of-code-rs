use crate::solutions::Solution;

pub struct Day03;

impl Solution for Day03 {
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

    const EXAMPLE_1: &str = r#"#...#
.....
.....
.....
#...#"#;

    const EXAMPLE_2: &str = r#".#..#
.....
.....
.#..#
....."#;

    const EXAMPLE_3: &str = r#".....
.....
.##..
.##..
....."#;

    const EXAMPLE_4: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;

    const EXAMPLE_5: &str = r#"#..#
.##.
.##.
#..#"#;

    const EXAMPLE_6: &str = r#"#...#
.....
..#.#
.....
#.#.#"#;

    const EXAMPLE_7: &str = r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#;

    const EXAMPLE_8: &str = r#".##..
.##.#
.....
#.##.
..##."#;

    const EXAMPLE_9: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    const EXAMPLE_10: &str = r#"#####
#####
#####
#####
#####"#;

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_1_test() {
        assert_eq!(1, Day03.part_one(EXAMPLE_1));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_2_test() {
        assert_eq!(1, Day03.part_one(EXAMPLE_2));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_3_test() {
        assert_eq!(1, Day03.part_one(EXAMPLE_3));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_4_test() {
        assert_eq!(1, Day03.part_one(EXAMPLE_4));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_5_test() {
        assert_eq!(2, Day03.part_one(EXAMPLE_5));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_6_test() {
        assert_eq!(2, Day03.part_one(EXAMPLE_6));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_7_test() {
        assert_eq!(2, Day03.part_one(EXAMPLE_7));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_8_test() {
        assert_eq!(2, Day03.part_one(EXAMPLE_8));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_9_test() {
        assert_eq!(5, Day03.part_one(EXAMPLE_9));
    }

    #[test]
    #[ignore = "unsolved"]
    fn part_one_example_10_test() {
        assert_eq!(30, Day03.part_one(EXAMPLE_10));
    }
}
