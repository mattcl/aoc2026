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
        let mut coords: Vec<Point2D<u8>> = Vec::default();
        let mut max_row = 0;

        for (r, line) in s.trim().lines().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                if ch == '#' {
                    row_grid[r].insert(c);
                    // this is probably more trouble than it's worth, but the
                    // far edge points can't have associated squares that we
                    // didn't already find
                    if r < 140 && c < 140 {
                        coords.push((c as u8, r as u8).into());
                    }
                }
            }
            max_row = r;
        }

        // brute force, lol
        // iterating over a fixed list of points worked out 6% better for some
        // reason, compared to using iter on the bitsets (which only yields set
        // bits via next_beyond(..)). This is probably because it more
        // efficiently parallelizes denser rows
        let Point2D { x: p1, y: p2 } = coords
            .par_iter()
            .map(|coord| {
                let r_idx = coord.y as usize;
                let cur = coord.x as usize;
                let mut p1 = 0_usize;
                let mut p2 = 0_usize;
                // for every dy, we need an equal dx _behind_ us.
                // we only need to check "right" and "down"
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
                        if row_grid[cur_row + dx].contains(next - dy)
                            && row_grid[r_idx + dx].contains(cur - dy)
                        {
                            if dy == 0 {
                                p1 += 1;
                            }
                            p2 += 1;
                        }
                    }
                }

                Point2D::new(p1, p2)
            })
            .sum();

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
