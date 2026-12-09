use std::str::FromStr;

use aoc_plumbing::Problem;
use aoc_std::{
    collections::matrix::SparseColMatrix, geometry::Point2D,
    math::linear::gaussian_elimination_sparse,
};
use fraction::{Fraction, One, ToPrimitive, Zero};
use nom::{
    IResult, branch,
    bytes::complete::tag,
    character::complete::{self, alpha1},
    combinator,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};
use rustc_hash::FxHashMap;
use xxhash_rust::xxh3::xxh3_64;

#[derive(Debug, Clone)]
pub struct LavaFlows {
    p1: Point2D<i32>,
    p2: Point2D<i32>,
}

impl FromStr for LavaFlows {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, raw_instructions) = parse_location_instructions(s).map_err(|e| e.to_owned())?;
        // // this will put all the exact value defs on top, followed by all the
        // // relative, followed by all the between
        // raw_instructions.sort_unstable_by_key(|i| i.instruction);

        // let mut coefficient_map = FxIndexSet::default();
        let mut coefficient_map = FxHashMap::default();
        coefficient_map.insert(xxh3_64("X".as_bytes()), coefficient_map.len());
        coefficient_map.insert(xxh3_64("SHOVEL".as_bytes()), 1);

        let mut values = vec![Point2D::zero(); raw_instructions.len()];
        let mut matrix = SparseColMatrix::new(raw_instructions.len(), raw_instructions.len());

        let mut next = 1;
        for (r, inst) in raw_instructions.into_iter().enumerate() {
            let a_idx = *coefficient_map.entry(inst.name).or_insert_with(|| {
                next += 1;
                next
            });
            matrix[r].set(a_idx, Point2D::one());
            match inst.instruction {
                Instruction::Value(v) => {
                    values[r] = v;
                }
                Instruction::Relative { delta, other } => {
                    let b_idx = *coefficient_map.entry(other).or_insert_with(|| {
                        next += 1;
                        next
                    });
                    matrix[r].set(b_idx, -Point2D::one());
                    values[r] = delta;
                }
                Instruction::Between { left, right } => {
                    let b_idx = *coefficient_map.entry(left).or_insert_with(|| {
                        next += 1;
                        next
                    });
                    let c_idx = *coefficient_map.entry(right).or_insert_with(|| {
                        next += 1;
                        next
                    });
                    matrix[r].set(b_idx, -Point2D::one() / Fraction::from(2));
                    matrix[r].set(c_idx, -Point2D::one() / Fraction::from(2));
                }
            }
        }

        matrix.update_cols();
        let res = gaussian_elimination_sparse(&mut matrix, &mut values, false);
        let p1 = Point2D {
            x: res[1].x.to_i32().unwrap_or_default(),
            y: res[1].y.to_i32().unwrap_or_default(),
        };

        let p2 = Point2D {
            x: res[0].x.to_i32().unwrap_or_default(),
            y: res[0].y.to_i32().unwrap_or_default(),
        };

        Ok(Self { p1, p2 })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct LocationInstruction {
    name: u64,
    instruction: Instruction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Instruction {
    Value(Point2D<Fraction>),
    // a = d + o
    // a - o = d
    Relative {
        delta: Point2D<Fraction>,
        other: u64,
    },
    // a = l - (l - r) / 2
    // 2a - l - r = 0
    // a - l/2 - r/2 = 0
    // a = l/2 + r/2
    // 2a = l + r
    // l = 2a - r
    // r = 2a - l
    Between {
        left: u64,
        right: u64,
    },
}

fn parse_location_instructions(input: &str) -> IResult<&str, Vec<LocationInstruction>> {
    separated_list1(complete::newline, parse_location_instruction)(input)
}

fn parse_location_instruction(input: &str) -> IResult<&str, LocationInstruction> {
    combinator::map(
        separated_pair(alpha1, tag(" is "), parse_instruction),
        |(name, instruction)| LocationInstruction {
            name: xxh3_64(name.as_bytes()),
            instruction,
        },
    )(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    branch::alt((parse_value, parse_between, parse_relative))(input)
}

fn parse_value(input: &str) -> IResult<&str, Instruction> {
    combinator::map(preceded(tag("at "), parse_coord), Instruction::Value)(input)
}

fn parse_relative(input: &str) -> IResult<&str, Instruction> {
    combinator::map(
        separated_pair(parse_coord, tag(" from "), alpha1),
        |(delta, other)| Instruction::Relative {
            delta,
            other: xxh3_64(other.as_bytes()),
        },
    )(input)
}

fn parse_between(input: &str) -> IResult<&str, Instruction> {
    combinator::map(
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        ),
        |(left, right): (&str, &str)| Instruction::Between {
            left: xxh3_64(left.as_bytes()),
            right: xxh3_64(right.as_bytes()),
        },
    )(input)
}

fn parse_coord(input: &str) -> IResult<&str, Point2D<Fraction>> {
    combinator::map(
        separated_pair(complete::i32, complete::char(','), complete::i32),
        |(x, y)| Point2D {
            x: x.into(),
            y: y.into(),
        },
    )(input)
}

// strings, yo. The fast cli doesn't do proper json output, to avoid serde.
#[cfg(feature = "lite")]
fn str_out(point: &Point2D<i32>) -> String {
    format!("\"{},{}\"", point.x, point.y)
}

#[cfg(not(feature = "lite"))]
fn str_out(point: &Point2D<i32>) -> String {
    format!("{},{}", point.x, point.y)
}

impl Problem for LavaFlows {
    const DAY: usize = 7;
    const TITLE: &'static str = "lava flows";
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
        let solution = LavaFlows::solve(&input).unwrap();
        assert_eq!(
            solution,
            Solution::new("10495,13511".into(), "14259,14236".into())
        );
    }

    // #[test]
    // fn example() {
    //     let input = "A is at 10606,13707
    // B is +17,-161 from A
    // C is -91,+60 from D
    // E is at 10379,13888
    // G is +0,-0 from H
    // SHOVEL is between F and C
    // F is at 9960,13817
    // D is between E and B";
    //     let solution = LavaFlows::solve(input).unwrap();
    //     assert_eq!(solution, Solution::new("10185,13797".into(), 0));
    // }
}
