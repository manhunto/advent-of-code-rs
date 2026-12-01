use crate::solutions::Solution;
use std::cmp::Reverse;
use std::collections::HashMap;

pub struct Day01;

impl Solution for Day01 {
    fn part_one(&self, input: &str) -> String {
        let mut map: HashMap<&str, u16> = HashMap::new();

        for line in input.lines() {
            map.entry(line).and_modify(|v| *v += 1).or_insert(1);
        }
        let mut sorted: Vec<_> = map.iter().collect();
        sorted.sort_by_key(|&(k, v)| (Reverse(*v), *k));

        sorted
            .iter()
            .take(3)
            .map(|(k, _)| k.parse::<usize>().unwrap())
            .product::<usize>()
            .to_string()
    }

    fn part_two(&self, input: &str) -> String {
        let mut map: HashMap<&str, u16> = HashMap::new();

        for line in input.lines() {
            map.entry(line).and_modify(|v| *v += 1).or_insert(1);
        }
        let mut sorted: Vec<_> = map.iter().collect();
        sorted.sort_by_key(|&(k, v)| (*v, *k));

        sorted
            .iter()
            .take(3)
            .map(|(k, _)| k.parse::<usize>().unwrap())
            .product::<usize>()
            .to_string()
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
    fn part_one_example() {
        assert_eq!("186276", Day01.part_one(EXAMPLE));
    }

    #[test]
    fn part_two_example() {
        assert_eq!("193050", Day01.part_two(EXAMPLE));
    }
}
