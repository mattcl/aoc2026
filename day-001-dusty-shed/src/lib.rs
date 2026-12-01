use std::str::FromStr;

use anyhow::bail;
use aoc_plumbing::Problem;
// use rustc_hash::FxHashMap;

#[derive(Debug, Clone)]
pub struct DustyShed {
    p1: usize,
    p2: usize,
}

impl FromStr for DustyShed {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // because of the hashing, this is 5 microseconds slower on my machine
        // let mut counts: FxHashMap<usize, usize> = FxHashMap::default();

        // for v in s.trim().lines().map(|l| l.parse::<usize>()) {
        //     match counts.entry(v?) {
        //         std::collections::hash_map::Entry::Occupied(mut occupied_entry) => {*occupied_entry.get_mut() += 1;},
        //         std::collections::hash_map::Entry::Vacant(vacant_entry) => {vacant_entry.insert(1);},
        //     }
        // }

        // let mut ranked: Vec<_> = counts.into_iter().collect();

        let mut counts = vec![u16::MAX; 1000];

        for v in s.trim().lines().map(|l| l.parse::<usize>()) {
            let v = v?;
            if counts[v] == u16::MAX {
                counts[v] = 1;
            } else {
                counts[v] += 1;
            }
        }

        let mut ranked: Vec<_> = counts
            .into_iter()
            .enumerate()
            .filter(|(_, v)| v < &u16::MAX)
            .collect();
        ranked.sort_unstable_by_key(|a| a.1);

        let (p2, p1) = match ranked.as_slice() {
            // this doesn't work for inputs with fewer than six unique values,
            // but none of the real inputs will be like that
            [a, b, c, .., d, e, f] => (a.0 * b.0 * c.0, d.0 * e.0 * f.0),
            _ => bail!("invalid input"),
        };

        Ok(Self { p1, p2 })
    }
}

impl Problem for DustyShed {
    const DAY: usize = 1;
    const TITLE: &'static str = "dusty shed";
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
        let solution = DustyShed::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(392977760, 93999312));
    }

    #[test]
    fn example() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let solution = DustyShed::solve(input).unwrap();
        assert_eq!(solution, Solution::new(186276, 193050));
    }
}
