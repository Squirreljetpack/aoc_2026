#![allow(unused_variables)]
use aoc_lib::_dbg;
// static mut TARGET: u64 = 0;
use strum::EnumString;

#[derive(Debug, EnumString, Clone, Copy, PartialEq)]
#[repr(u8)]
enum Color {
    r,
    o,
    y,
    g,
    b,
    v,
}

fn parse(s: &str) -> Vec<Option<Color>> {
    (0..s.len())
        .map(|i| s[i..i + 1].parse::<Color>().ok())
        .collect()
}

fn check_period(nums: &[Option<Color>], period: usize) -> bool {
    for i in 0..period {
        let mut c = None;
        for n in nums[i..].iter().step_by(period) {
            match (c, n) {
                (_, None) => {}
                (Some(c), Some(d)) if c != *d => return false,
                _ => c = n.clone(),
            }
        }
    }
    return true;
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut sum = 0;
    for l in input.lines() {
        let nums = parse(l);
        _dbg!(&nums);
        let period = (1..nums.len())
            .find(|&p| check_period(&nums, p))
            .unwrap_or(nums.len());
        sum += period;
    }

    Some(sum)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut nums = vec![];
    for l in input.lines() {
        nums.append(&mut parse(l));
    }

    let period = (1..nums.len())
        .find(|&p| check_period(&nums, p))
        .unwrap_or(nums.len());

    Some(period)
}

// --------------------------------------------- //
advent_of_code::solution!(4);
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
