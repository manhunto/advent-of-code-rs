use crate::solutions::Solution;
use itertools::Itertools;
use std::cmp::Reverse;

pub struct Day01;

impl Solution for Day01 {
    fn part_one(&self, input: &str) -> String {
        self.solve(input, Order::MostFrequentFirst)
    }

    fn part_two(&self, input: &str) -> String {
        self.solve(input, Order::LeastFrequentFirst)
    }
}

impl Day01 {
    fn solve(&self, input: &str, order: Order) -> String {
        let mut frequencies: Vec<(u64, usize)> = Self::parse(input)
            .into_iter()
            .counts()
            .into_iter()
            .collect();
        order.sort(&mut frequencies);

        frequencies
            .iter()
            .take(3)
            .map(|(number, _)| number)
            .product::<u64>()
            .to_string()
    }

    fn parse(input: &str) -> Vec<u64> {
        input.lines().map(|line| line.parse().unwrap()).collect()
    }
}

enum Order {
    MostFrequentFirst,
    LeastFrequentFirst,
}

impl Order {
    fn sort(&self, frequencies: &mut [(u64, usize)]) {
        match self {
            Order::MostFrequentFirst => {
                frequencies.sort_by_key(|&(number, count)| (Reverse(count), number))
            }
            Order::LeastFrequentFirst => {
                frequencies.sort_by_key(|&(number, count)| (count, number))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    #[test]
    fn part_one_example_test() {
        assert_eq!("186276", Day01.part_one(EXAMPLE));
    }

    #[test]
    fn part_two_example_test() {
        assert_eq!("193050", Day01.part_two(EXAMPLE));
    }
}
