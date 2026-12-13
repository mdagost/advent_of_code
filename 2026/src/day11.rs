use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op { Lt, Gt }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Condition {
    op: Op,
    value: i64,
}

impl Condition {
    fn check(&self, x: i64) -> bool {
        match self.op {
            Op::Lt => x < self.value,
            Op::Gt => x > self.value,
        }
    }
}

impl FromStr for Condition {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
		let s = s.strip_prefix("if acc ").unwrap();
		let op = match &s[0..=1] {
			"< " => Op::Lt,
			"> " => Op::Gt,
			_ => panic!("Unknown operator!!")
		};
		let value: i64 = s[2..].parse()?;
		Ok(Condition{op, value})
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
	value: i64,
	negate: bool,
	condition: Option<Condition>
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.strip_prefix("acc = ").unwrap();
		let (main, condition) = match s.split_once(" if ") {
    		Some((main, cond)) => (main, Some(("if ".to_string()+cond).parse::<Condition>()?)),
    		None => (s, None),
		};
		let (value, negate) = if let Some(n) = main.strip_prefix("acc +") {
    		(n.trim().parse::<i64>()?, false)       // acc + <number>
		} else if let Some(n) = main.strip_suffix("- acc") {
    		(n.trim().parse::<i64>()?, true)        // <number> - acc
		} else {
			panic!("Malformed!!")
		};

        Ok(Self { value: value, negate: negate, condition: condition })
    }
}

impl Instruction {
    fn apply(&self, input: i64) -> i64 {		
		if let Some(c) = self.condition {
			if !c.check(input) {
				return input;
			}
		};

		let mut output = input.clone();
		if self.negate {
			output *= -1;
		}

		output += self.value;
		output
    }

	fn _rev_apply(&self, input: i64) -> Vec<i64> {		
		let mut output = Vec::new();
		
		let i = input;

		// result of the rule
		let mut o = i - self.value;
		if self.negate {
			o *= -1;
		}

		// conditional path
		if let Some(c) = self.condition {
			// if condition is true we push
			// the value of the rule
			if c.check(o) {
				output.push(o);
			}
			// if we'd fail the condition pass
			// it through
			if !c.check(i) {
				output.push(input);
			}
		} else {
			// if there is no condition we just
			// push the value of the rule
			output.push(o);
		}
		output
	}

	// interval version of rev_apply: all x such that apply(x) lands in `s`.
	fn rev_apply_set(&self, s: &[Iv]) -> Vec<Iv> {
		// undo the arithmetic: x + value = y, or value - x = y
		let mapped: Vec<Iv> = s.iter().map(|&(a, b)| {
			if self.negate { (self.value - b, self.value - a) }
			else { (a - self.value, b - self.value) }
		}).collect();

		let Some(c) = self.condition else { return normalize(mapped); };
		let mut out = Vec::new();

		// rule fired: x must satisfy the condition
		for &(a, b) in &mapped {
			let (lo, hi) = match c.op {
				Op::Lt => (a, b.min(c.value - 1)),
				Op::Gt => (a.max(c.value + 1), b),
			};
			if lo <= hi { out.push((lo, hi)); }
		}
		// passed through: x is already in s and the condition is false
		for &(a, b) in s {
			let (lo, hi) = match c.op {
				Op::Lt => (a.max(c.value), b),
				Op::Gt => (a, b.min(c.value)),
			};
			if lo <= hi { out.push((lo, hi)); }
		}
		normalize(out)
	}
}

#[aoc_generator(day11)]
fn input_generator(input: &str) -> Result<Vec<Instruction>> {
    input.lines()
	.map(str::parse)
	.collect()
}

type Iv = (i64, i64); // inclusive range

fn normalize(mut v: Vec<Iv>) -> Vec<Iv> {
	v.sort();
	let mut out: Vec<Iv> = Vec::new();
	for (a, b) in v {
		match out.last_mut() {
			Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
			_ => out.push((a, b)),
		}
	}
	out
}

#[aoc(day11, part1)]
fn part1(input: &Vec<Instruction>) -> i64 {
	input.iter()
	.fold(2026, |acc, ins| ins.apply(acc))
}

#[aoc(day11, part2)]
fn part2(input: &Vec<Instruction>) -> usize {
	// input.iter().rev()
	// .fold(HashSet::from([2026]), |acc, i| {
    //     let next: HashSet<_> = acc.into_iter().flat_map(|e| i.rev_apply(e)).collect();
	// 	//let mut sorted: Vec<_> = next.iter().collect();
    //     //sorted.sort();
    //     //println!("{:?}", sorted);
    //     next
	// })
	// .len()
	input.iter().rev()
		.fold(vec![(2026, 2026)], |s, i| i.rev_apply_set(&s))
		.iter()
		.map(|&(a, b)| (b - a + 1) as usize)
		.sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_condition_parse() {
		let c: Condition = "if acc < 460".parse().unwrap();
		assert_eq!(c, Condition{op: Op::Lt, value: 460});
		
		let c: Condition = "if acc > 46".parse().unwrap();
		assert_eq!(c, Condition{op: Op::Gt, value: 46});
    }

	#[test]
	fn test_instruction_parse() {
		let i: Instruction = "acc = 1538 - acc".parse().unwrap();
		assert_eq!(i, Instruction {
			value: 1538,
			negate: true,
			condition: None });

		let i: Instruction = "acc = acc + -8 if acc > 1554".parse().unwrap();
		assert_eq!(i, Instruction {
			value: -8,
			negate: false,
			condition: Some(
				Condition {
					value: 1554,
					op: Op::Gt
				})
			}
		);
	}

	#[test]
	fn test_instruction_rev_apply() {
		let i: Instruction = "acc = acc + -359".parse().unwrap();
		assert_eq!(i._rev_apply(2026), vec![2385]);

		let i: Instruction = "acc = 4769 - acc if acc < 2385".parse().unwrap();
		assert_eq!(i._rev_apply(2385), vec![2384, 2385]);

		let i: Instruction = "acc = acc + 1 if acc > 2380".parse().unwrap();
        assert_eq!(i._rev_apply(2380), vec![2380]);
	    assert_eq!(i._rev_apply(2381), vec![]);
		assert_eq!(i._rev_apply(2384), vec![2383]);
	}
}
