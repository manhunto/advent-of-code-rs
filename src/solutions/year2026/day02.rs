use crate::solutions::Solution;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::str::Bytes;

const COLORS: &[u8; 6] = b"roygbv";
const START: u8 = b'r';

pub struct Day02;

impl Solution for Day02 {
    fn part_one(&self, input: &str) -> usize {
        std::iter::once(START)
            .chain(Self::colors(input))
            .tuple_windows()
            .map(|(from, to)| Self::distance(from, to))
            .sum()
    }

    fn part_two(&self, input: &str) -> usize {
        let counts = Self::colors(input).counts();

        Self::repeat_distance(&counts) + Self::path_distance(counts.into_keys().collect())
    }
}

impl Day02 {
    fn colors(input: &str) -> Bytes<'_> {
        input.trim().bytes()
    }

    fn repeat_distance(counts: &HashMap<u8, usize>) -> usize {
        counts
            .values()
            .map(|count| (count - 1) * COLORS.len())
            .sum()
    }

    fn path_distance(mut remaining: HashSet<u8>) -> usize {
        let mut current = START;
        let mut total = 0;

        while let Some((next, step)) = remaining
            .iter()
            .map(|&color| (color, Self::distance(current, color)))
            .max_by_key(|&(_, step)| step)
        {
            total += step;
            current = next;
            remaining.remove(&next);
        }

        total
    }

    fn distance(from: u8, to: u8) -> usize {
        if from == to {
            return COLORS.len();
        }

        (Self::position(to) + COLORS.len() - Self::position(from)) % COLORS.len()
    }

    fn position(color: u8) -> usize {
        COLORS
            .iter()
            .position(|&candidate| candidate == color)
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example_test() {
        assert_eq!(16, Day02.part_one("obbvb"));
        assert_eq!(11, Day02.part_one("roygbv"));
        assert_eq!(30, Day02.part_one("vbgyor"));
        assert_eq!(35, Day02.part_one("vvvvvv"));
    }

    #[test]
    fn part_two_example_test() {
        assert_eq!(32, Day02.part_two("rybryb"));
        assert_eq!(33, Day02.part_two("vrvbvg"));
        assert_eq!(55, Day02.part_two("groovyyoyo"));
        assert_eq!(103, Day02.part_two("roygbvroygbvroygbv"));
    }

    #[test]
    fn distance_test() {
        assert_eq!(1, Day02::distance(b'r', b'o'));
        assert_eq!(4, Day02::distance(b'o', b'v'));
        assert_eq!(6, Day02::distance(b'r', b'r'));
        assert_eq!(1, Day02::distance(b'v', b'r'));
    }
}
