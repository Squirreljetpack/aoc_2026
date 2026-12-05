#![allow(unused_variables)]
// static mut TARGET: u64 = 0;

use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Instruction {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

pub fn parse(s: &str) -> Vec<Instruction> {
    s.split_whitespace()
        .map(|token| {
            let inner = token
                .strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .unwrap();

            if inner == "oct" {
                Instruction::Oct
            } else if inner == "bksp" {
                Instruction::Bksp
            } else if let Some(rest) = inner.strip_prefix('*') {
                Instruction::Mul(rest.parse().unwrap())
            } else if let Some(rest) = inner.strip_prefix('/') {
                Instruction::Div(rest.parse().unwrap())
            } else if let Some((a, b)) = inner.split_once("->") {
                Instruction::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else {
                Instruction::Append(inner.parse().unwrap())
            }
        })
        .collect()
}

impl Instruction {
    pub fn apply(self, mut n: usize) -> usize {
        match self {
            Self::Append(d) => {
                let digits = if d == 0 { 1 } else { d.ilog10() + 1 };
                n * 10_usize.pow(digits) + d
            }
            Self::Div(x) => n / x,
            Self::Mul(x) => n * x,
            Self::Replace(from, to) => {
                assert!(from < 10 && to < 10);
                if n == 0 && from == 0 {
                    return to;
                }
                let delta = to as isize - from as isize;
                let mut digit = 1;
                while digit <= n {
                    if (n / digit) % 10 == from {
                        n = n.wrapping_add_signed(delta * (digit as isize));
                    }
                    digit *= 10;
                }
                n
            }
            Self::Oct => {
                let mut new = 0;
                let mut mul = 1;
                while n > 0 {
                    let d = n.rem_euclid(8);
                    n = n.div_euclid(8);

                    new += mul * d;
                    mul *= 10;
                }
                new
            }
            Self::Bksp => n / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let instructions = parse(input);
    let mut queue = vec![(0, 0)];
    let mut reachable = HashSet::new();
    while let Some(n) = queue.pop() {
        for i in &instructions {
            let value = i.apply(n.0);
            if n.1 + 1 < 3 {
                queue.push((value, n.1 + 1));
            } else {
                reachable.insert(value);
            }
        }
    }

    let ret = reachable.iter().sum();
    Some(ret)
}

pub fn part_two(input: &str) -> Option<usize> {
    let instructions = parse(input);
    let mut queue = vec![0];
    let mut seen = HashSet::new();
    seen.insert(0);
    while let Some(n) = queue.pop() {
        for i in &instructions {
            let value = i.apply(n);
            if value > 9999 {
                continue;
            }
            if seen.insert(value) {
                queue.push(value);
            }
        }
    }

    let ret = seen.iter().sum();
    Some(ret)
}

// --------------------------------------------- //
advent_of_code::solution!(5);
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
        assert_eq!(result, Some(35332647));
    }
}
