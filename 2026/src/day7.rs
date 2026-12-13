//! Every instruction is a linear equation on point positions, so the whole
//! input is one linear system solved by Gauss–Jordan elimination.
//!
//!   `A is at x,y`          =>  A           = (x, y)
//!   `B is dx,dy from A`    =>  B - A       = (dx, dy)
//!   `D is between E and B` =>  2D - E - B  = (0, 0)
//!
//! x and y share the same coefficients, so the augmented matrix carries two
//! right-hand-side columns: [ M | bx | by ].

use anyhow::{Context, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::HashMap;
use std::str::FromStr;

const EPS: f64 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pos {
    x: f64,
    y: f64,
}

impl FromStr for Pos {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let (x, y) = s.split_once(',').context("malformed position")?;
        Ok(Pos { x: x.trim().parse()?, y: y.trim().parse()? })
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Constraint {
    At(Pos),
    Offset { by: Pos, from: String },
    Between(String, String),
}

#[derive(Clone, Debug, PartialEq)]
struct Instruction {
    id: String,
    constraint: Constraint,
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let (id, rest) = s.split_once(" is ").context("malformed instruction")?;

        let constraint = if let Some(coords) = rest.strip_prefix("at ") {
            Constraint::At(coords.parse()?)
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").context("malformed 'between'")?;
            Constraint::Between(a.trim().to_string(), b.trim().to_string())
        } else if let Some((by, from)) = rest.split_once(" from ") {
            Constraint::Offset { by: by.parse()?, from: from.trim().to_string() }
        } else {
            bail!("unknown instruction: {s}");
        };

        Ok(Instruction { id: id.trim().to_string(), constraint })
    }
}

/// Builds the augmented matrix and solves for `target`'s position.
fn solve(instructions: &[Instruction], target: &str) -> Result<Pos> {
    // Assign each id a column.
    fn intern<'a>(col: &mut HashMap<&'a str, usize>, id: &'a str) -> usize {
        let next = col.len();
        *col.entry(id).or_insert(next)
    }
    let mut col: HashMap<&str, usize> = HashMap::new();
    let mut terms: Vec<(Vec<(usize, f64)>, Pos)> = Vec::with_capacity(instructions.len());
    for ins in instructions {
        let me = intern(&mut col, &ins.id);
        terms.push(match &ins.constraint {
            Constraint::At(p) => (vec![(me, 1.0)], *p),
            Constraint::Offset { by, from } => {
                (vec![(me, 1.0), (intern(&mut col, from), -1.0)], *by)
            }
            Constraint::Between(a, b) => (
                vec![(me, 2.0), (intern(&mut col, a), -1.0), (intern(&mut col, b), -1.0)],
                Pos { x: 0.0, y: 0.0 },
            ),
        });
    }
    let t = *col.get(target).with_context(|| format!("{target} not in input"))?;

    // Augmented rows: n coefficients, then bx, then by.
    let n = col.len();
    let (bx, by) = (n, n + 1);
    let mut rows: Vec<Vec<f64>> = terms
        .into_iter()
        .map(|(coeffs, rhs)| {
            let mut row = vec![0.0; n + 2];
            for (c, v) in coeffs {
                row[c] += v; // += handles degenerate cases like "A is between A and B"
            }
            row[bx] = rhs.x;
            row[by] = rhs.y;
            row
        })
        .collect();

    // Gauss–Jordan elimination with partial pivoting.
    let mut pivot_row = vec![None; n];
    let mut r = 0;
    for c in 0..n {
        let Some(p) = (r..rows.len()).max_by(|&i, &j| rows[i][c].abs().total_cmp(&rows[j][c].abs()))
        else {
            break; // every row already used as a pivot
        };
        if rows[p][c].abs() < EPS {
            continue; // free column: this id is not pinned down
        }
        rows.swap(r, p);

        let inv = 1.0 / rows[r][c];
        rows[r].iter_mut().for_each(|v| *v *= inv);

        let pivot = rows[r].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            let f = row[c];
            if i != r && f != 0.0 {
                for k in c..n + 2 {
                    row[k] -= f * pivot[k];
                }
            }
        }
        pivot_row[c] = Some(r);
        r += 1;
    }

    // Rows left without a pivot read 0 = rhs; a nonzero rhs means contradictory input.
    if rows[r..].iter().any(|row| row[bx].abs() > EPS || row[by].abs() > EPS) {
        bail!("instructions are inconsistent");
    }

    // The target is determined only if its row doesn't depend on any free column.
    let row = &rows[pivot_row[t].with_context(|| format!("{target} is undetermined"))?];
    if (0..n).any(|c| c != t && row[c].abs() > EPS) {
        bail!("{target} depends on an undetermined point");
    }
    Ok(Pos { x: row[bx], y: row[by] })
}

fn fmt_coord(v: f64) -> String {
    if (v - v.round()).abs() < EPS { format!("{}", v.round()) } else { format!("{v}") }
}

#[aoc_generator(day7)]
fn input_generator(input: &str) -> Result<Vec<Instruction>> {
    input.lines().filter(|l| !l.trim().is_empty()).map(str::parse).collect()
}

fn answer(input: &[Instruction], target: &str) -> String {
    let p = solve(input, target).unwrap_or_else(|e| panic!("no unique solution: {e}"));
    format!("{},{}", fmt_coord(p.x), fmt_coord(p.y))
}

#[aoc(day7, part1)]
fn part1(input: &[Instruction]) -> String {
    answer(input, "SHOVEL")
}

#[aoc(day7, part2)]
fn part2(input: &[Instruction]) -> String {
    answer(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../input/2026/day7_test1.txt");

    #[test]
    fn parse_pos() {
        assert_eq!("1,2".parse::<Pos>().unwrap(), Pos { x: 1.0, y: 2.0 });
        assert_eq!("+17,-161".parse::<Pos>().unwrap(), Pos { x: 17.0, y: -161.0 });
    }

    #[test]
    fn parse_instructions() {
        let p = |s: &str| s.parse::<Instruction>().unwrap().constraint;
        assert_eq!(p("A is at 10606,13707"), Constraint::At(Pos { x: 10606.0, y: 13707.0 }));
        assert_eq!(
            p("B is +17,-161 from A"),
            Constraint::Offset { by: Pos { x: 17.0, y: -161.0 }, from: "A".into() }
        );
        assert_eq!(p("D is between E and B"), Constraint::Between("E".into(), "B".into()));
    }

    #[test]
    fn sample() {
        assert_eq!(part1(&input_generator(SAMPLE).unwrap()), "10185,13797");
    }

    #[test]
    fn solves_cycle_propagation_cannot() {
        // A and C each depend on the other; only a simultaneous solve finds them.
        let input = "B is at 0,0\nD is at 12,0\nA is between B and C\nC is between A and D\nSHOVEL is +0,+1 from A";
        assert_eq!(part1(&input_generator(input).unwrap()), "4,1");
    }
}
