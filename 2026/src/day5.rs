use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use std::collections::HashSet;

#[aoc_generator(day5)]
fn input_generator(_input: &str) -> () {
}

fn append(input: i32, n: i32) -> i32 {
	format!("{}{}", input.to_string(), n)
	.parse::<i32>()
	.unwrap()
}

fn mult(input: i32, n: i32) -> i32 {
	input * n
}

fn div(input: i32, n: i32) -> i32 {
	input / n
}

fn replace(input: i32, a: i32, b: i32) -> i32 {
	input.to_string()
	.replace(&a.to_string(),& b.to_string())
	.parse::<i32>()
	.unwrap()
}

fn oct(input: i32) -> i32 {
	format!("{:o}", input)
	.parse::<i32>()
	.unwrap()
}

fn backspace(input: i32) -> i32 {
	let input_str = input.to_string();
	if input_str.len() == 1 {
		0
	} else {
		input_str[..(input_str.len() - 1)]
		.parse::<i32>()
		.unwrap()
	}
}

type F = fn(i32) -> i32;

// [9] [*9] [/2] [1->9] [oct] [bksp]
const _BUTTONS_TEST: [F; 6] = [
	|i| append(i, 9),
	|i| mult(i, 9),
	|i| div(i, 2),
	|i| replace(i, 1, 9),
	oct,
	backspace
];

// [*5] [oct] [7] [0->9] [bksp] [8] [1->9] [/3] [*6]
const BUTTONS: [F; 9] = [
	|i| mult(i, 5),
	oct,
	|i| append(i, 7),
	|i| replace(i, 0, 9),
	backspace,
	|i| append(i, 8),
	|i| replace(i, 1, 9),
	|i| div(i, 3),
	|i| mult(i, 6)
];

#[aoc(day5, part1)]
fn part1(_: &()) -> i32 {
	let results: HashSet<i32> =
	(1..=3)
	.flat_map(|k| {
		std::iter::repeat(BUTTONS.iter().copied())
		.take(k)
		.multi_cartesian_product()
	})
	.map(|combo| combo.iter().fold(0, |acc, f| f(acc)))
	.collect();

	println!("{:?}", results.iter().sorted());

	// 22618 is too low
	results.iter().sum()
}

fn neighbors(s: i32) -> Vec<i32> {
	BUTTONS
	.iter()
	.map(|f| f(s))
	.filter(|e| e.to_string().len() <= 4)
	.collect()
}

#[aoc(day5, part2)]
fn part2(_: &()) -> i32 {
	let mut visited: HashSet<i32> = HashSet::new();
	let mut open = vec![0];

	while let Some(s) = open.pop() {
		if !visited.insert(s) {
			// already expanded
			continue;
		}

		open.extend(
			neighbors(s)
			.into_iter()
			.filter(|n| !visited.contains(n))
		);
	}

	//println!("{:?}", visited);
	let total: i32 = visited.iter().sum();
	total
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
    fn test_append() {
		assert_eq!(append(0, 3), 3);
		assert_eq!(append(3, 3), 33);
    }

	#[test]
    fn test_mult() {
		assert_eq!(mult(0, 11), 0);
		assert_eq!(mult(123, 11), 1353);
    }

	#[test]
    fn test_div() {
		assert_eq!(div(118, 7), 16);
		assert_eq!(div(16, 7), 2);
    }

	#[test]
    fn test_replace() {
		assert_eq!(replace(101, 1, 8), 808);
		assert_eq!(replace(0, 0, 8), 8);
    }

	#[test]
    fn test_oct() {
		assert_eq!(oct(123), 173);
		assert_eq!(oct(173), 255);
    }

	#[test]
    fn test_backspace() {
		assert_eq!(backspace(26), 2);
		assert_eq!(backspace(2), 0);
		assert_eq!(backspace(0), 0);
    }

	#[test]
	fn test_combos() {
		assert_eq!(div(oct(append(0, 9)), 2), 5);
		assert_eq!(mult(div(append(0, 9), 2), 9), 36);
	}

}
