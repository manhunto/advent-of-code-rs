use crate::solutions::Solution;
use itertools::Itertools;

pub struct Day02;

impl Solution for Day02 {
    fn part_one(&self, input: &str) -> usize {
        let mut moves = 0usize;

        for (a, b) in std::iter::once(b'r')
            .chain(input.trim().bytes())
            .tuple_windows()
        {
            moves += distance(a, b);
        }

        moves
    }

    fn part_two(&self, input: &str) -> usize {
        let mut vec = std::iter::once(b'r')
            .chain(input.trim().bytes())
            .collect::<Vec<_>>();
        let mut pointer = vec.remove(0);
        let mut map = vec.iter().counts();
        let mut moves = 0usize;

        loop {
            let best = map
                .iter()
                .map(|(&name, _)| (name, distance(pointer, *name)))
                .max_by_key(|&(_, s)| s);

            if let Some(best) = best {
                moves += best.1;
                pointer = *best.0;

                if let Some(count) = map.get_mut(&pointer) {
                    *count -= 1;
                    if *count == 0 {
                        map.remove(&pointer);
                    }
                }
            } else {
                break;
            }
        }

        moves
    }
}

fn distance(a: u8, b: u8) -> usize {
    let letters = b"roygbv";
    if a == b {
        return letters.len();
    }

    let a_position = letters.iter().position(|&c| c == a).unwrap();
    let b_position = letters.iter().position(|&c| c == b).unwrap();

    let diff = b_position as isize - a_position as isize;

    diff.rem_euclid(letters.len() as isize) as usize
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
        assert_eq!(1, distance(b'r', b'o'));
        assert_eq!(4, distance(b'o', b'v'));
        assert_eq!(6, distance(b'r', b'r'));
        assert_eq!(1, distance(b'v', b'r'))
    }
}
