use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::HashMap;


#[aoc_generator(day1)]
fn input_generator(input: &str) -> Result<Vec<i32>> {
    input.lines()
	.map(|line| Ok(line.parse()?))
	.collect()
}

#[aoc(day1, part1)]
fn part1(input: &Vec<i32>) -> i32 {
	let mut counts = HashMap::new();

    for num in input {
		*counts.entry(num).or_insert(0) += 1;
	}
	
	let mut freqs: Vec<(&i32, usize)> = counts.into_iter().collect();
	freqs.sort_by_key(|t| std::cmp::Reverse(t.1));
	//println!("{:?}", &freqs[..=2]);
	
	let answer = freqs[..=2].into_iter().map(|e| *e.0).reduce(|acc, e| acc * e).unwrap();
	answer
}

#[aoc(day1, part2)]
fn part2(input: &Vec<i32>) -> i32 {
	let mut counts = HashMap::new();

    for num in input {
		*counts.entry(num).or_insert(0) += 1;
	}
	
	let mut freqs: Vec<(&i32, usize)> = counts.into_iter().collect();
	freqs.sort_by_key(|t| t.1);
	//println!("{:?}", &freqs[..=2]);
	
	let answer = freqs[..=2].into_iter().map(|e| *e.0).reduce(|acc, e| acc * e).unwrap();
	answer
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample1() {
	assert!(true);
    }

}
