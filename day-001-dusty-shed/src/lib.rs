use std::str::FromStr;
// use std::{
//     cmp::Reverse,
//     collections::BinaryHeap,
//     str::FromStr
// };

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

        let mut counts = vec![0; 1000];

        for v in s.trim().lines().map(|l| l.parse::<usize>()) {
            let v = v?;
            counts[v] += 1;
        }

        // let mut min: BinaryHeap<(i32, usize)> = BinaryHeap::with_capacity(3);
        // let mut max: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::with_capacity(3);

        // let mut iter = counts.into_iter().enumerate().filter(|(_, c)| c > &0);

        // for _ in 0..3 {
        //     if let Some((idx, count)) = iter.next() {
        //         max.push(Reverse((count, idx)));
        //         min.push((count, idx));
        //     }
        // }

        // for (idx, count) in iter {
        //     if let Some(mut smallest) = max.peek_mut() && count > smallest.0.0 {
        //         *smallest = Reverse((count, idx));
        //     }
        //     if let Some(mut largest) = min.peek_mut() && count < largest.0 {
        //         *largest = (count, idx);
        //     }
        // }

        // let p1 = max.into_iter().map(|Reverse((_, v))| v).product();
        // let p2 = min.into_iter().map(|(_, v)| v).product();

        // this is still faster than the binary heap, even though it allocates
        // way more. It's probably because comparisons don't need to be made on
        // every iter outside of the quicksort
        let mut ranked: Vec<_> = counts
            .into_iter()
            .enumerate()
            .filter(|(_, v)| *v > 0)
            .collect();
        ranked.sort_unstable_by_key(|a| a.1);

        let p2 = ranked[0].0 * ranked[1].0 * ranked[2].0;
        let len = ranked.len();
        let p1 = ranked[len - 1].0 * ranked[len - 2].0 * ranked[len - 3].0;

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
