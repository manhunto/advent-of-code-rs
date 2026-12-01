use crate::solutions::Solution;
use itertools::Itertools;
use std::cmp::Ordering;

pub struct Day01;

impl Solution for Day01 {
    fn part_one(&self, input: &str) -> u64 {
        self.solve(input, Order::MostFrequentFirst)
    }

    fn part_two(&self, input: &str) -> u64 {
        self.solve(input, Order::LeastFrequentFirst)
    }
}

impl Day01 {
    fn solve(&self, input: &str, order: Order) -> u64 {
        Self::parse(input)
            .into_iter()
            .counts()
            .into_iter()
            .sorted_by(|frequency, other| order.compare(frequency, other))
            .take(3)
            .map(|(number, _)| number)
            .product()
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
    fn compare(
        &self,
        (number, count): &(u64, usize),
        (other_number, other_count): &(u64, usize),
    ) -> Ordering {
        let by_count = match self {
            Order::MostFrequentFirst => other_count.cmp(count),
            Order::LeastFrequentFirst => count.cmp(other_count),
        };

        by_count.then(number.cmp(other_number))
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
        assert_eq!(186276, Day01.part_one(EXAMPLE));
    }

    #[test]
    fn part_two_example_test() {
        assert_eq!(193050, Day01.part_two(EXAMPLE));
    }
}
