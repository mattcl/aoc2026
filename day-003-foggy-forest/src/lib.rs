use std::str::FromStr;

use aoc_plumbing::Problem;
use aoc_std::{collections::bitset::BitSet192, geometry::Point2D};
use rayon::prelude::*;

#[derive(Debug, Clone)]
pub struct FoggyForest {
    p1: usize,
    p2: usize,
}

impl FromStr for FoggyForest {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut row_grid = vec![BitSet192::default(); 141];
        let mut col_grid = vec![BitSet192::default(); 141];
        let mut max_row = 0;

        for (r, line) in s.trim().lines().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                if ch == '#' {
                    row_grid[r].insert(c);
                    col_grid[c].insert(r);
                }
            }
            max_row = r;
        }

        // brute force, lol
        let Point2D { x: p1, y: p2 } = row_grid.par_iter().enumerate().map(|(r_idx, row)| {
            let mut p1 = 0_usize;
            let mut p2 = 0_usize;
            for cur in row.iter() {
                // for every dy, we need an equal dx _behind_ us
                for dy in 0..=cur {
                    let cur_row = r_idx + dy;

                    if cur_row >= max_row {
                        break;
                    }

                    for next in row_grid[r_idx + dy].iter_beyond(cur) {
                        let dx = next - cur;

                        if cur_row + dx > max_row {
                            break;
                        }

                        // c3 = next - dy, r3 = cur_row + dx
                        // c4 = cur - dy, r4 = row + dx
                        if col_grid[next - dy].contains(cur_row + dx) && col_grid[cur - dy].contains(r_idx + dx) {
                            if dy == 0 {
                                p1 += 1;
                            }
                            p2 += 1;
                        }
                    }
                }
            }

            Point2D::new(p1, p2)
        }).sum();

        Ok(Self { p1, p2 })
    }
}

impl Problem for FoggyForest {
    const DAY: usize = 3;
    const TITLE: &'static str = "foggy forest";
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
        let solution = FoggyForest::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(408, 2529));
    }

    #[test]
    fn example() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let solution = FoggyForest::solve(input).unwrap();
        assert_eq!(solution, Solution::new(1, 5));
    }

    #[test]
    fn example2() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        let solution = FoggyForest::solve(input).unwrap();
        assert_eq!(solution, Solution::new(91, 196));
    }

    #[test]
    fn example3() {
        let input = ".#...
....#
.....
#....
...#.";
        let solution = FoggyForest::solve(input).unwrap();
        assert_eq!(solution, Solution::new(0, 1));
    }
}
