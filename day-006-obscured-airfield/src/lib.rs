use std::str::FromStr;

use anyhow::{anyhow, bail};
use aoc_plumbing::Problem;
use aoc_std::{collections::BitSet, geometry::Point2D};

const FIXED_POINTS: &[Point2D<i16>] = &[
    Point2D { x: 47, y: 30 },
    Point2D { x: 29, y: 59 },
    Point2D { x: 56, y: 35 },
];

const TEST_FIXED_POINTS: &[Point2D<i16>] = &[
    Point2D { x: 11, y: 20 },
    Point2D { x: 10, y: 22 },
    Point2D { x: 12, y: 20 },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Light {
    connections: Vec<usize>,
    coord: Point2D<i16>,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            connections: Default::default(),
            coord: Point2D::new(i16::MIN, i16::MIN),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ObscuredAirfieldGen<const N: usize> {
    p1: usize,
    p2: Point2D<i16>,
}

impl<const N: usize> FromStr for ObscuredAirfieldGen<N> {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // don't bother dynamically sizing this for the test version
        let mut lights: Vec<Light> = vec![Light::default(); 2027];
        let mut max_light = 0;

        for line in s.trim().lines() {
            let (id, connections) = line
                .split_once('-')
                .ok_or_else(|| anyhow!("invalid input"))?;
            let id: usize = id.parse()?;
            max_light = max_light.max(id);
            for conn in connections.split(',').map(|c| c.parse()) {
                let conn = conn?;
                // these are short enough that this overhead isn't a problem, or
                // at least isn't worse than trying to use hash sets or
                // sort/dedup afterward
                if !lights[id].connections.contains(&conn) {
                    lights[id].connections.push(conn);
                }
                if !lights[conn].connections.contains(&id) {
                    lights[conn].connections.push(id);
                }
            }
        }
        let num_lights = lights.iter().filter(|l| !l.connections.is_empty()).count();
        let len = num_lights.isqrt();

        // find a corner
        let corner = (0..max_light + 1)
            .find(|&i| lights[i].connections.len() == 2)
            .unwrap_or_default();
        let grid = fill_coords(corner, len, &mut lights);
        let mid = grid[len / 2][len / 2];

        let p2 = find_desired(N, &lights)?;

        Ok(Self { p1: mid, p2 })
    }
}

fn fill_coords(corner: usize, len: usize, lights: &mut [Light]) -> Vec<Vec<usize>> {
    let mut seen: BitSet<32> = BitSet::default();
    seen.insert(corner);
    let mut grid = vec![vec![usize::MAX; len]; len];
    grid[0][0] = corner;
    lights[corner].coord = Point2D::default();
    // pick a neighbor, which must be an edge, to assume is along x axis
    let mut corner_conn_iter = lights[corner].connections.iter().copied();
    let mut cur = corner_conn_iter.next();

    let mut cur_x = 1;
    while let Some(next) = cur {
        grid[0][cur_x] = next;
        lights[next].coord = Point2D::new(cur_x as i16, 0);
        cur_x += 1;
        seen.insert(next);
        if lights[next].connections.len() == 2 {
            break;
        }
        cur = lights[next]
            .connections
            .iter()
            .find(|&&c| lights[c].connections.len() < 4 && !seen.contains(c))
            .copied();
    }

    let default_coord = Point2D::new(i16::MIN, i16::MIN);

    for row in 1..len {
        for col in 0..len {
            let prev = grid[row - 1][col];
            if let Some(next) = lights[prev]
                .connections
                .iter()
                .find(|&&c| !seen.contains(c))
                .copied()
            {
                grid[row][col] = next;
                lights[next].coord = Point2D::new(col as i16, row as i16);
                seen.insert(next);
            }
        }
        // if we've seen all the points we need to see, including the midpoint,
        // we can break early without determining the rest
        if row >= len / 2
            && lights[1].coord != default_coord
            && lights[2].coord != default_coord
            && lights[3].coord != default_coord
        {
            break;
        }
    }

    grid
}

fn find_desired(target: usize, lights: &[Light]) -> anyhow::Result<Point2D<i16>> {
    let points = if target == 2026 {
        FIXED_POINTS
    } else {
        TEST_FIXED_POINTS
    };

    let one = lights[1].coord;
    let target = lights[target].coord;

    let candidates_two = (points[1] - points[0]).transformations();
    let candidates_three = (points[2] - points[0]).transformations();

    for i in 0..8 {
        let two = one + candidates_two[i];
        let three = one + candidates_three[i];

        if lights[2].coord == two && lights[3].coord == three {
            let candidates_target = (target - one).rev_transformations();
            return Ok(points[0] + candidates_target[i]);
        }
    }

    bail!("invalid input");
}

// strings, yo. The fast cli doesn't do proper json output, to avoid serde.
#[cfg(feature = "lite")]
impl<const N: usize> ObscuredAirfieldGen<N> {
    fn str_out(&self) -> String {
        format!("\"{},{}\"", self.p2.x, self.p2.y)
    }
}

#[cfg(not(feature = "lite"))]
impl<const N: usize> ObscuredAirfieldGen<N> {
    fn str_out(&self) -> String {
        format!("{},{}", self.p2.x, self.p2.y)
    }
}

impl<const N: usize> Problem for ObscuredAirfieldGen<N> {
    const DAY: usize = 6;
    const TITLE: &'static str = "obscured airfield";
    const README: &'static str = include_str!("../README.md");

    type ProblemError = anyhow::Error;
    type P1 = usize;
    type P2 = String;

    fn part_one(&mut self) -> Result<Self::P1, Self::ProblemError> {
        Ok(self.p1)
    }

    fn part_two(&mut self) -> Result<Self::P2, Self::ProblemError> {
        Ok(self.str_out())
    }
}

pub type ObscuredAirfield = ObscuredAirfieldGen<2026>;

#[cfg(test)]
mod tests {
    use aoc_plumbing::Solution;

    use super::*;

    #[test]
    #[ignore]
    fn full_dataset() {
        let input = std::fs::read_to_string("input.txt").expect("Unable to load input");
        let solution = ObscuredAirfield::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(943, "43,58".into()));
    }

    #[test]
    fn example() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let solution = ObscuredAirfieldGen::<7>::solve(input).unwrap();
        assert_eq!(solution, Solution::new(6, "12,22".into()));
    }
}
