use std::str::FromStr;

use anyhow::anyhow;
use aoc_plumbing::Problem;

const ADJUST: usize = 100_000_000_000_000;

#[derive(Debug, Clone)]
pub struct WordPass {
    p1: String,
    p2: String,
}

impl FromStr for WordPass {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut iter = s.lines();
        let part = iter.next().ok_or_else(|| anyhow!("invalid input"))?;
        let (_, seed) = part
            .split_once(": ")
            .ok_or_else(|| anyhow!("invalid input"))?;

        let part = iter.next().ok_or_else(|| anyhow!("invalid input"))?;
        let (_, start) = part
            .split_once(": ")
            .ok_or_else(|| anyhow!("invalid input"))?;

        let start: usize = start.parse()?;

        let part = iter.next().ok_or_else(|| anyhow!("invalid input"))?;
        let (_, length) = part
            .split_once(": ")
            .ok_or_else(|| anyhow!("invalid input"))?;

        let length: usize = length.parse()?;

        let min_len = length + start - 1;

        let p1 = (start - 1..min_len)
            .map(|i| fast_step_byte(seed.as_bytes(), i as i64) as char)
            .collect();
        let p2 = (start - 1 + ADJUST..min_len + ADJUST)
            .map(|i| fast_step_byte(seed.as_bytes(), i as i64) as char)
            .collect();

        Ok(Self { p1, p2 })
    }
}

#[allow(unused)]
fn run_step(step: usize, data: &mut Vec<u8>) {
    for i in (step - 1..2 * step - 1).rev() {
        data.push(data[i]);
    }
}

fn fast_step_byte(seed: &[u8], idx: i64) -> u8 {
    let len = seed.len() as i64;
    if idx < len {
        return seed[idx as usize];
    }

    let d = 1 - 8 * (len - idx);
    let s = 1 + (d.isqrt() - 1) / 2;
    let r = len + (s * (1 + s) / 2) - 1;
    let start = s + r - idx - 1;

    fast_step_byte(seed, start)
}

// strings, yo. The fast cli doesn't do proper json output, to avoid serde.
#[cfg(feature = "lite")]
fn str_out(out: &str) -> String {
    format!("\"{out}\"")
}

#[cfg(not(feature = "lite"))]
fn str_out(out: &str) -> String {
    out.into()
}

impl Problem for WordPass {
    const DAY: usize = 8;
    const TITLE: &'static str = "word pass";
    const README: &'static str = include_str!("../README.md");

    type ProblemError = anyhow::Error;
    type P1 = String;
    type P2 = String;

    fn part_one(&mut self) -> Result<Self::P1, Self::ProblemError> {
        Ok(str_out(&self.p1))
    }

    fn part_two(&mut self) -> Result<Self::P2, Self::ProblemError> {
        Ok(str_out(&self.p2))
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
        let solution = WordPass::solve(&input).unwrap();
        assert_eq!(
            solution,
            Solution::new("sdpbwhcbpghcssbw".into(), "dppcsdpghwbsdpgc".into())
        );
    }

    #[test]
    fn example() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let solution = WordPass::solve(input).unwrap();
        assert_eq!(
            solution,
            Solution::new("dceacbed".into(), "edebcaac".into())
        );
    }
}
