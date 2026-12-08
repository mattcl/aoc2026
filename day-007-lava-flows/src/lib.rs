use std::str::FromStr;

use anyhow::anyhow;
use aoc_plumbing::Problem;
use aoc_std::{collections::{FxIndexMap, FxIndexSet, matrix::Matrix}, geometry::Point2D, math::linear::gaussian_elimination_under};
use fraction::{Fraction, One, ToPrimitive};
use nom::{IResult, branch, bytes::complete::tag, character::complete::{self, alpha1}, combinator, multi::separated_list1, sequence::{preceded, separated_pair}};
use rustc_hash::{FxHashMap, FxHashSet};


#[derive(Debug, Clone)]
pub struct LavaFlows {
    p1: Point2D<i32>,
    p2: Point2D<i32>,
}

impl FromStr for LavaFlows {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, mut raw_instructions) = parse_location_instructions(s).map_err(|e| e.to_owned())?;
        // this will put all the exact value defs on top, followed by all the
        // relative, followed by all the between
        raw_instructions.sort_unstable_by_key(|i| i.instruction);

        let mut value_map = FxHashMap::default();

        let mut i = 0;
        while i < raw_instructions.len() {
            let inst = &raw_instructions[i];
            if let Instruction::Value(v) = &inst.instruction {
                value_map.insert(inst.name, *v);
            } else {
                break;
            }
            i += 1;
        }

        let ref_marker = i;

        let mut coefficient_map = FxIndexSet::default();
        coefficient_map.insert("X");
        coefficient_map.insert("SHOVEL");

        for inst in raw_instructions.iter().skip(ref_marker) {
            match inst.instruction {
                Instruction::Relative { delta, other } => {
                    if let Some(v) = value_map.get(other).copied() {
                        value_map.insert(inst.name, v + delta);
                        coefficient_map.remove(inst.name);
                    } else if let Some(v) = value_map.get(inst.name).copied() {
                        value_map.insert(other, v - delta);
                        coefficient_map.remove(other);
                    } else {
                        coefficient_map.insert(inst.name);
                        coefficient_map.insert(other);
                    }
                },
                Instruction::Between { left, right } => {
                    if !value_map.contains_key(inst.name) {
                        coefficient_map.insert(inst.name);
                    }

                    if !value_map.contains_key(left) {
                        coefficient_map.insert(left);
                    }

                    if !value_map.contains_key(right) {
                        coefficient_map.insert(right);
                    }
                },
                _ => unreachable!("there should be no value variants here"),
            }
        }

        let n = coefficient_map.len();
        let mut matrix: Matrix<Point2D<Fraction>> = Matrix::new(n, n + 1);

        let mut row = 0;
        for inst in raw_instructions.into_iter().skip(ref_marker) {
            match inst.instruction {
                Instruction::Relative { delta, other } => {
                    match (value_map.get(inst.name), value_map.get(other)) {
                        (None, None) => {
                            let a = coefficient_map.get_index_of(inst.name).ok_or_else(|| anyhow!("invalid input"))?;
                            let b = coefficient_map.get_index_of(other).ok_or_else(|| anyhow!("invalid input"))?;

                            matrix[row][a] = Point2D::one();
                            matrix[row][b] = -Point2D::one();
                            matrix[row][n] = Point2D { x: delta.x.into(), y: delta.y.into() };
                        },
                        (None, Some(ov)) => {
                            let a = coefficient_map.get_index_of(inst.name).ok_or_else(|| anyhow!("invalid input"))?;
                            matrix[row][a] = Point2D::one();
                            let v = ov + delta;
                            matrix[row][n] = Point2D { x: v.x.into(), y: v.y.into() };
                        },
                        (Some(av), None) => {
                            let b = coefficient_map.get_index_of(other).ok_or_else(|| anyhow!("invalid input"))?;
                            matrix[row][b] = Point2D::one();
                            let v = av - delta;
                            matrix[row][n] = Point2D { x: v.x.into(), y: v.y.into() };
                        },
                        // are both sides in the value map? if so, skip this
                        (Some(_), Some(_)) => {
                            continue;
                        },
                    }
                },
                Instruction::Between { left, right } => {
                    match (value_map.get(inst.name), value_map.get(left), value_map.get(right)) {
                        (None, None, None) => {
                            let a = coefficient_map.get_index_of(inst.name).ok_or_else(|| anyhow!("invalid input"))?;
                            let b = coefficient_map.get_index_of(left).ok_or_else(|| anyhow!("invalid input"))?;
                            let c = coefficient_map.get_index_of(right).ok_or_else(|| anyhow!("invalid input"))?;

                            matrix[row][a] = Point2D::one();
                            matrix[row][b] = -Point2D::one() / Fraction::from(2);
                            matrix[row][c] = -Point2D::one() / Fraction::from(2);
                        },
                        (None, None, Some(rv)) => {
                            let a = coefficient_map.get_index_of(inst.name).ok_or_else(|| anyhow!("invalid input"))?;
                            let b = coefficient_map.get_index_of(left).ok_or_else(|| anyhow!("invalid input"))?;

                            matrix[row][a] = Point2D::one();
                            matrix[row][b] = -Point2D::one() / Fraction::from(2);
                            matrix[row][n] = Point2D { x: rv.x.into(), y: rv.y.into() } / Fraction::from(2);
                        },
                        (None, Some(lv), None) => {
                            let a = coefficient_map.get_index_of(inst.name).ok_or_else(|| anyhow!("invalid input"))?;
                            let c = coefficient_map.get_index_of(right).ok_or_else(|| anyhow!("invalid input"))?;

                            matrix[row][a] = Point2D::one();
                            matrix[row][c] = -Point2D::one() / Fraction::from(2);
                            matrix[row][n] = Point2D { x: lv.x.into(), y: lv.y.into() } / Fraction::from(2);
                        },
                        (None, Some(lv), Some(rv)) => {
                            let a = coefficient_map.get_index_of(inst.name).ok_or_else(|| anyhow!("invalid input"))?;

                            matrix[row][a] = Point2D::one();
                            let v = lv + rv;
                            matrix[row][n] = Point2D { x: v.x.into(), y: v.y.into() } / Fraction::from(2);
                        },
                        (Some(av), None, None) => {
                            let b = coefficient_map.get_index_of(left).ok_or_else(|| anyhow!("invalid input"))?;
                            let c = coefficient_map.get_index_of(right).ok_or_else(|| anyhow!("invalid input"))?;

                            matrix[row][b] = Point2D::one() / Fraction::from(2);
                            matrix[row][c] = Point2D::one() / Fraction::from(2);
                            matrix[row][n] = Point2D { x: av.x.into(), y: av.y.into() };
                        },
                        (Some(av), None, Some(rv)) => {
                            let b = coefficient_map.get_index_of(left).ok_or_else(|| anyhow!("invalid input"))?;
                            matrix[row][b] = Point2D::one();
                            let v = av * 2 - rv;
                            matrix[row][n] = Point2D { x: v.x.into(), y: v.y.into() };
                        },
                        (Some(av), Some(lv), None) => {
                            let c = coefficient_map.get_index_of(right).ok_or_else(|| anyhow!("invalid input"))?;
                            matrix[row][c] = Point2D::one();
                            let v = av * 2 - lv;
                            matrix[row][n] = Point2D { x: v.x.into(), y: v.y.into() };
                        },
                        (Some(_), Some(_), Some(_)) => {
                            continue;
                        },
                    }
                },
                _ => unreachable!("there should be no value variants here"),
            }
            row += 1;
        }

        let vals = gaussian_elimination_under(&mut matrix, false);

        let p1 = Point2D {
            x: vals[1].x.to_i32().unwrap_or_default(),
            y: vals[1].y.to_i32().unwrap_or_default(),
        };

        let p2 = Point2D {
            x: vals[0].x.to_i32().unwrap_or_default(),
            y: vals[0].y.to_i32().unwrap_or_default(),
        };

        Ok(Self { p1, p2 })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct LocationInstruction<'a> {
    name: &'a str,
    instruction: Instruction<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Instruction<'a> {
    Value(Point2D<i32>),
    // a = d + o
    // a - o = d
    Relative { delta: Point2D<i32>, other: &'a str },
    // a = l - (l - r) / 2
    // 2a - l - r = 0
    // a - l/2 - r/2 = 0
    // a = l/2 + r/2
    // 2a = l + r
    // l = 2a - r
    // r = 2a - l
    Between { left: &'a str, right: &'a str },
}

fn parse_location_instructions<'a>(input: &'a str) -> IResult<&'a str, Vec<LocationInstruction<'a>>> {
    separated_list1(complete::newline, parse_location_instruction)(input)

}

fn parse_location_instruction<'a>(input: &'a str) -> IResult<&'a str, LocationInstruction<'a>> {
    combinator::map(
        separated_pair(
            alpha1,
            tag(" is "),
            parse_instruction,
        ),
        |(name, instruction)| LocationInstruction { name, instruction }
    )(input)
}

fn parse_instruction<'a>(input: &'a str) -> IResult<&'a str, Instruction<'a>> {
    branch::alt((
        parse_value,
        parse_between,
        parse_relative,
    ))(input)
}

fn parse_value<'a>(input: &'a str) -> IResult<&'a str, Instruction<'a>> {
    combinator::map(
        preceded(tag("at "), parse_coord),
        Instruction::Value
    )(input)
}

fn parse_relative<'a>(input: &'a str) -> IResult<&'a str, Instruction<'a>> {
    combinator::map(
        separated_pair(parse_coord, tag(" from "), alpha1),
        |(delta, other)| Instruction::Relative { delta, other }
    )(input)
}

fn parse_between<'a>(input: &'a str) -> IResult<&'a str, Instruction<'a>> {
    combinator::map(
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        ),
        |(left, right)| Instruction::Between { left, right }
    )(input)
}

fn parse_coord(input: &str) -> IResult<&str, Point2D<i32>> {
    combinator::map(
        separated_pair(complete::i32, complete::char(','), complete::i32),
        |(x, y)| Point2D { x, y }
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
        assert_eq!(solution, Solution::new("10495,13511".into(), "14259,14236".into()));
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
