use std::str::FromStr;

use aoc_plumbing::Problem;

// this performs about the same as checking chunks, but it avoids most
// allocations (we don't have to allocate the first chunk)
fn find_min_len(bytes: &[u8]) -> usize {
    'outer: for min in 1..=bytes.len() {
        for idx in 0..min {
            let mut stripe = bytes[idx..]
                .iter()
                .step_by(min)
                // it would be nice to avoid this additional filter, but some
                // of the strings for part 1 might start with a wildcard
                .filter(|&&b| b != b'?');

            if let Some(start) = stripe.next()
                && !stripe.all(|b| b == start)
            {
                continue 'outer;
            }
        }

        return min;
    }
    bytes.len()
}

#[derive(Debug, Clone)]
pub struct PerilousPier {
    p1: usize,
    p2: usize,
}

impl FromStr for PerilousPier {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        // this is 20 microseconds faster that splitting on chars
        let p1 = s.as_bytes().split(|&b| b == b'\n').map(find_min_len).sum();
        // this is faster than str replace(..)
        let buffer: Vec<_> = s.bytes().filter(|&b| b != b'\n').collect();
        let p2 = find_min_len(&buffer);

        Ok(Self { p1, p2 })
    }
}

impl Problem for PerilousPier {
    const DAY: usize = 4;
    const TITLE: &'static str = "perilous pier";
    const README: &'static str = include_str!("../README.md");

    type ProblemError = anyhow::Error;
    type P1 = usize;
    type P2 = usize;

    fn part_one(&mut self) -> Result<Self::P1, Self::ProblemError> {
        Ok(self.p1)
    }

    fn part_two(&mut self) -> Result<Self::P2, Self::ProblemError> {
        Ok(self.p2)
    }
}

#[cfg(test)]
mod tests {
    use aoc_plumbing::Solution;

    use super::*;

    #[test]
    #[ignore]
    fn full_dataset() {
        let input = std::fs::read_to_string("input.txt").expect("Unable to load input");
        let solution = PerilousPier::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(7964, 1579));
    }

    #[test]
    fn example() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let solution = PerilousPier::solve(input).unwrap();
        assert_eq!(solution, Solution::new(16, 29));
    }
}
