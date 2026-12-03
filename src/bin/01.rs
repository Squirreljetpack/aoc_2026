#![allow(unused_variables)]
// static mut TARGET: u64 = 0;

use aoc_lib::collections::VecMap;

fn parse(s: &str) -> VecMap<u64, u64> {
    let mut lines = s.lines();
    let mut r = VecMap::new();
    while let Some(u) = lines.next() {
        *r.get_or_insert_mut(u.parse().unwrap(), 0) += 1;
    }
    r
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut v = parse(input);
    v.select_nth_unstable_by(2, |(_, v1), (_, v2)| v2.cmp(v1));
    let keys = v.keys_slice();

    Some(keys[0] * keys[1] * keys[2])
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut v = parse(input);
    v.select_nth_unstable_by(2, |(_, v1), (_, v2)| v1.cmp(v2));
    let keys = v.keys_slice();

    Some(keys[0] * keys[1] * keys[2])
}

// --------------------------------------------- //
advent_of_code::solution!(1);
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
