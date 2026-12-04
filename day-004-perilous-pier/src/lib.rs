use std::str::FromStr;

use aoc_plumbing::Problem;

fn find_min_len(bytes: &[u8]) -> usize {
    let lower_bound = (bytes.len() / 200).max(1);
    'outer: for min in lower_bound..bytes.len() {
        let mut iter = bytes.chunks(min);
        let mut working = match iter.next().map(|v| v.to_vec()) {
            Some(v) => v,
            None => {
                return usize::MAX;
            }
        };
        // okay, now let's check all the next chunks against this one
        for chunk in iter {
            for (idx, byte) in working.iter_mut().enumerate() {
                if idx >= chunk.len() {
                    return min;
                }
                *byte &= chunk[idx];
                if *byte == 0 {
                    continue 'outer;
                }
            }
        }

        return min;
    }
    bytes.len()
}

fn to_mask(byte: u8) -> u8 {
    match byte {
        b'r' => 1,
        b'o' => 2,
        b'y' => 4,
        b'g' => 8,
        b'b' => 16,
        b'v' => 32,
        _ => 0b111111,
    }
}

#[derive(Debug, Clone)]
pub struct PerilousPier {
    p1: usize,
    p2: usize,
}

impl FromStr for PerilousPier {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut p1 = 0;

        let mut buffer = Vec::with_capacity(20_000);
        for line in s.trim().lines() {
            let region = buffer.len()..buffer.len() + line.len();
            for &ch in line.as_bytes() {
                let v = to_mask(ch);
                buffer.push(v);
            }
            p1 += find_min_len(&buffer[region]);
        }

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
