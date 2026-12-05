use std::str::FromStr;

use anyhow::bail;
use aoc_plumbing::Problem;
use aoc_std::collections::BitSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Button {
    Bksp,
    Div(u8),
    Mul(u8),
    Append(u8),
    Oct,
    Replace { left: u8, right: u8 },
}

impl Button {
    pub fn modify(&self, input: u16) -> u16 {
        let output = match self {
            Button::Append(v) => input.saturating_mul(10).saturating_add(*v as u16),
            Button::Mul(v) => input.saturating_mul(*v as u16),
            Button::Div(v) => input / (*v as u16),
            Button::Replace { left, right } => {
                fixed_width_replace(input, *left as u16, *right as u16)
            }
            Button::Oct => fixed_width_octal(input),
            Button::Bksp => input / 10,
        };

        if output >= 10_000 { input } else { output }
    }
}

fn fixed_width_octal(input: u16) -> u16 {
    let a = input % 8;
    let b = (input / 8) % 8 * 10;
    let c = (input / 64) % 8 * 100;
    let d = (input / 512) % 8 * 1_000;
    let e = (input / 4096) % 8 * 10_000;

    a + b + c + d + e
}

fn fixed_width_replace(input: u16, left: u16, right: u16) -> u16 {
    let a = input % 10;
    let b = (input / 10) % 10;
    let c = (input / 100) % 10;
    let d = (input / 1_000) % 10;

    replace(a, left, right, true)
        + replace(b, left, right, input >= 10) * 10
        + replace(c, left, right, input >= 100) * 100
        + replace(d, left, right, input >= 1000) * 1_000
}

// this isn't actually faster than the branching version, likely because the
// number of operations
fn replace(digit: u16, left: u16, right: u16, cutoff: bool) -> u16 {
    let cond = digit == left && cutoff;
    u16::from(cond) * right + u16::from(!cond) * digit
}

#[derive(Debug, Clone)]
pub struct RhythmicFactory {
    buttons: Vec<Button>,
}

impl FromStr for RhythmicFactory {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut buttons = Vec::default();
        for part in s.trim().split(' ') {
            buttons.push(match part.as_bytes() {
                [b'[', b'*', x, b']'] => Button::Mul(x - b'0'),
                [b'[', b'/', x, b']'] => Button::Div(x - b'0'),
                [b'[', x, b'-', b'>', y, b']'] => Button::Replace {
                    left: x - b'0',
                    right: y - b'0',
                },
                [b'[', x, b']'] => Button::Append(x - b'0'),
                b"[oct]" => Button::Oct,
                b"[bksp]" => Button::Bksp,
                _ => bail!("invalid input: {}", s),
            });
        }

        // sorting with the given enum order is a 9% improvement, probably
        // because of the order certain numbers get generated
        buttons.sort();

        Ok(Self { buttons })
    }
}

fn dfs(buttons: &[Button], val_cache: &mut [u8], depth: u8, cur: u16) {
    if depth >= 3 {
        return;
    }

    for button in buttons {
        let next = button.modify(cur);
        if val_cache[next as usize] <= depth {
            continue;
        }
        val_cache[next as usize] = depth;
        if depth < 3 {
            dfs(buttons, val_cache, depth + 1, next);
        }
    }
}

// for whatever reason, using this vs iterating over the cache impacts part 2
// on my machine. Maybe because of the allocator?
// fn dfs(buttons: &[Button], val_cache: &mut [u8], sum: &mut usize, depth: u8, cur: u16) {
//     if depth >= 3 {
//         return;
//     }

//     for button in buttons {
//         let next = button.modify(cur);
//         if val_cache[next as usize] <= depth {
//             continue;
//         }
//         val_cache[next as usize] = depth;
//         *sum += next as usize;
//         if depth < 3 {
//             dfs(buttons, val_cache, sum, depth + 1, next);
//         }
//     }
// }

impl Problem for RhythmicFactory {
    const DAY: usize = 5;
    const TITLE: &'static str = "rhythmic factory";
    const README: &'static str = include_str!("../README.md");

    type ProblemError = anyhow::Error;
    type P1 = usize;
    type P2 = usize;

    fn part_one(&mut self) -> Result<Self::P1, Self::ProblemError> {
        let mut val_cache = vec![u8::MAX; 1_000];
        val_cache[0] = 0;
        // Because this is such a small set, dfs is almost 5x faster than bfs
        // here. That doesn't hold for part 2
        dfs(&self.buttons, &mut val_cache, 0, 0);
        Ok(val_cache
            .into_iter()
            .enumerate()
            .filter(|(_, r)| *r != u8::MAX)
            .fold(0_usize, |acc, (v, _)| acc + v))
    }

    fn part_two(&mut self) -> Result<Self::P2, Self::ProblemError> {
        let mut val_cache: BitSet<157> = BitSet::default();
        // compared to ArrayDeque or VecDeque, we know we have to allocate this
        // memory anyway, and we know we can't have more than this many numbers,
        // so let't just keep appending and just track our start position
        let mut fringe = Vec::with_capacity(10_000);
        fringe.push(0);
        let mut idx = 0;
        val_cache.insert(0);
        let mut sum = 0;

        while idx < fringe.len() {
            let cur = fringe[idx];
            for button in self.buttons.iter() {
                let next = button.modify(cur);
                if next == cur || val_cache.contains(next as usize) {
                    continue;
                }
                val_cache.insert(next as usize);
                sum += next as usize;
                fringe.push(next);
            }
            idx += 1;
        }
        Ok(sum)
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
        let solution = RhythmicFactory::solve(&input).unwrap();
        assert_eq!(solution, Solution::new(17925, 41404222));
    }

    #[test]
    fn example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let solution = RhythmicFactory::solve(input).unwrap();
        assert_eq!(solution, Solution::new(4268, 35332647));
    }
}
