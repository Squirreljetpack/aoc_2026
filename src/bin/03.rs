#![allow(unused_variables)]
// static mut TARGET: u64 = 0;

use aoc_lib::_dbg;

fn parse(s: &str) -> Vec<Vec<usize>> {
    let mut r = Vec::new();
    for l in s.lines() {
        let mut v = vec![];
        for (i, c) in l.chars().enumerate() {
            if c == '#' {
                v.push(i);
            }
        }
        r.push(v);
    }
    r
}

pub fn part_one(input: &str) -> Option<isize> {
    let g = parse(input);
    let mut count = 0;

    let rows = g.len().saturating_sub(1);
    for (i, row) in g.iter().enumerate() {
        let l = row.len().saturating_sub(1);
        for j in 0..l {
            for j2 in (j + 1)..(l + 1) {
                let j = row[j];
                let j2 = row[j2];
                let d = j2 - j;
                if i + d >= g.len() {
                    break;
                }
                if square(&g, [i, j], d) {
                    count += 1
                }
            }
        }
    }

    Some(count as isize)
}

fn square(sq: &Vec<Vec<usize>>, [i, j]: [usize; 2], d: usize) -> bool {
    sq[i + d].binary_search(&j).is_ok() && sq[i + d].binary_search(&(j + d)).is_ok()
}

fn rsquare(sq: &Vec<Vec<usize>>, [i, j]: [usize; 2], [i2, j2]: [usize; 2]) -> bool {
    let [id, jd] = [j2 - j, i2 - i];
    _dbg!(i, j, i2, j2, id, jd);
    sq[i + id].binary_search(&(j - jd)).is_ok() && sq[i2 + id].binary_search(&(j2 - jd)).is_ok()
}

pub fn part_two(input: &str) -> Option<isize> {
    let g = parse(input);
    let mut count = 0;
    let size = g.len();

    for (i, row) in g.iter().enumerate() {
        _dbg!(i);
        for j in 0..row.len() {
            let j = row[j];
            // look in the rightwards quadrant, constrained by the space on the left & bottom
            for i2 in i..size {
                _dbg!(i2);
                if i2 - i > j {
                    break;
                }
                let j_start = match g[i2].binary_search(&(j + 1)) {
                    Ok(i) => i,
                    Err(i) => i,
                };
                for j2 in &g[i2][j_start..] {
                    _dbg!(j2);
                    if i2 + (j2 - j) >= size {
                        // bottom right is not too low
                        break;
                    }
                    if rsquare(&g, [i, j], [i2, *j2]) {
                        count += 1
                    }
                }
            }
        }
    }

    Some(count)
}

// --------------------------------------------- //
advent_of_code::solution!(3);
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(196));
    }
}
