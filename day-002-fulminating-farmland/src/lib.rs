use std::str::FromStr;

use aoc_plumbing::Problem;

// r, o, y, g, b, v
fn char_to_offset(ch: u8) -> u8 {
    match ch {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!("input woould be invalid"),
    }
}

fn jump_dist(cur: u8, target: u8) -> usize {
    if cur < target {
        (target - cur) as usize
    } else if cur > target {
        (target + 6 - cur) as usize
    } else {
        6
    }
}

#[derive(Debug, Clone)]
pub struct FulminatingFarmland {
    p1: usize,
    p2: usize,
}

impl FromStr for FulminatingFarmland {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut cur = 0;
        let mut p1 = 0;

        let mut counts: [usize; 6] = [0, 0, 0, 0, 0, 0];

        for &b in s.trim().as_bytes() {
            let next = char_to_offset(b);
            counts[next as usize] += 1;
            p1 += jump_dist(cur, next);
            cur = next;
        }

        // the best jump is always going to be to amother of our current
        // position (starting on `r'), then to the furthest char from us.
        let mut cur = 0_u8;
        let mut pos = 5_u8;

        // initially
        let mut p2 = 6 * counts[0];

        // then furthest, repeat
        while pos > 0 {
            if counts[pos as usize] > 0 {
                // -1 since we used one moving from the previous location
                p2 += jump_dist(cur, pos) + 6 * (counts[pos as usize] - 1);
                cur = pos;
            }
            pos -= 1;
        }

        Ok(Self { p1, p2 })
    }
}

impl Problem for FulminatingFarmland {
    const DAY: usize = 2;
    const TITLE: &'static str = "fulminating farmland";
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
        let solution = FulminatingFarmland::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(3856, 6415));
    }

    #[test]
    fn example() {
        let input = "groovyyoyo";
        let solution = FulminatingFarmland::solve(input).unwrap();
        assert_eq!(solution, Solution::new(37, 55));

        let input = "roygbvroygbvroygbv";
        let solution = FulminatingFarmland::solve(input).unwrap();
        assert_eq!(solution, Solution::new(23, 103));
    }
}
