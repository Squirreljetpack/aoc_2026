#![allow(unused_variables)]
// static mut TARGET: u64 = 0;

fn parse(s: &str) -> () {

}

pub fn part_one(input: &str) -> Option<isize> {
    let _ = parse(input);

    let ret = 0;
    Some(ret as isize)
}

pub fn part_two(input: &str) -> Option<isize> {
    let _ = parse(input);

    let ret = 0;
    Some(ret as isize)
}

// --------------------------------------------- //
advent_of_code::solution!(3);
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
