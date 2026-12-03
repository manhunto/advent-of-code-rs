use crate::solutions::Solution;
use itertools::Itertools;
use std::collections::hash_map::Entry;

const COLORS: &[u8; 6] = b"roygbv";
const START: u8 = b'r';

pub struct Day02;

impl Solution for Day02 {
    fn part_one(&self, input: &str) -> usize {
        std::iter::once(START)
            .chain(input.trim().bytes())
            .tuple_windows()
            .map(|(from, to)| Self::distance(from, to))
            .sum()
    }

    fn part_two(&self, input: &str) -> usize {
        let mut current = START;
        let mut counts = input.trim().bytes().counts();
        let mut total = 0usize;

        while let Some((next, step)) = counts
            .keys()
            .map(|&color| (color, Self::distance(current, color)))
            .max_by_key(|&(_, step)| step)
        {
            total += step;
            current = next;

            if let Entry::Occupied(mut entry) = counts.entry(next) {
                *entry.get_mut() -= 1;
                if *entry.get() == 0 {
                    entry.remove();
                }
            }
        }

        total
    }
}

impl Day02 {
    fn distance(from: u8, to: u8) -> usize {
        if from == to {
            return COLORS.len();
        }

        let from_position = COLORS.iter().position(|&color| color == from).unwrap();
        let to_position = COLORS.iter().position(|&color| color == to).unwrap();

        (to_position + COLORS.len() - from_position) % COLORS.len()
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
        assert_eq!(1, Day02::distance(b'v', b'r'))
    }
}
