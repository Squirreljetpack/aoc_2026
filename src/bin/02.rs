#![allow(unused_variables)]
// static mut TARGET: u64 = 0;

fn parse(s: &str) -> [u64; 2] {
    let mut steps = 0;
    let mut last = 0;
    for c in s.chars() {
        let u = match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => break,
        };
        if u <= last {
            steps += 1;
        }
        last = u;
    }
    [steps, last]
}

pub fn part_one(input: &str) -> Option<u64> {
    let [s, o] = parse(input);
    Some(6 * s + o - 1)
}

pub fn part_two(input: &str) -> Option<isize> {
    let mut steps = 0;
    let mut min = 6;
    for c in input.chars() {
        let u = match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => break,
        };
        steps += 1;
        min = min.min((u - 1).max(1));
    }
    let ret = (steps - 1) * 6 + min;
    Some(ret as isize)
}

// --------------------------------------------- //
advent_of_code::solution!(2);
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
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(103));
    }
}
