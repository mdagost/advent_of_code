use anyhow::anyhow;
use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::HashMap;
use std::collections::hash_map::Entry;


#[aoc_generator(day2)]
fn input_generator(input: &str) -> Vec<char> {
    input
	.chars()
	.collect()
}

fn wp_dist(wp1: char, wp2: char) -> i32 {
	let wps = HashMap::from([
		('r', 1),
		('o', 2),
		('y', 3),
		('g', 4),
		('b', 5),
		('v', 6)
	]);

	let dist = wps[&wp2] - wps[&wp1];
	if dist > 0 {
		dist
	} else {
		// go to the end first
		(wps[&'v'] - wps[&wp1]) + wps[&wp2]
	}
}

#[aoc(day2, part1)]
fn part1(input: &Vec<char>) -> i32 {
	let mut dist = 0;
	let mut last_wp = 'r';
	for wp in input {
		//println!("{:?}", wp);
		dist += wp_dist(last_wp, *wp);
		last_wp = *wp;
	}
	dist
}

fn get_colors_by_dist(start_wp: char) -> Vec<char> {
	let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
	let n = colors.len();

	let start = colors.iter().position(|e| *e == start_wp).unwrap();
	colors.iter().rev().cycle().skip(n - 1 - start % n).take(n).copied().collect()
}

fn get_next_instruction(start_wp: char, instructions: &mut HashMap<char, i32>) -> Result<char> {
	for wp in get_colors_by_dist(start_wp) {
		if let Entry::Occupied(mut e) = instructions.entry(wp) {
			if *e.get() > 1 {
				*e.get_mut() -= 1;
			} else {
				e.remove();
			}
			return Ok(wp);
		}
	}
	return Err(anyhow!("We should never get here!"));
}

#[aoc(day2, part2)]
fn part2(input: &Vec<char>) -> i32 {
	// build up our counts of available instructions
	let mut instructions = HashMap::<char, i32>::new();
	for wp in input {
		*instructions.entry(*wp).or_insert(0) += 1;	
	}
	
	let mut last_wp = 'r';
	let mut dist = 0;
	while instructions.len() > 0 {
		let wp = get_next_instruction(last_wp, &mut instructions).unwrap();
		//println!("Next instruction is {:?}", wp);
		dist += wp_dist(last_wp, wp);
		//println!("Dist is now {:?}", dist);
		last_wp = wp;
	}
	dist
}

#[cfg(test)]
mod tests {
	use super::{wp_dist, get_colors_by_dist};

    #[test]
    fn test_wp_dist() {
		assert_eq!(wp_dist('r', 'b'), 4);
		assert_eq!(wp_dist('o', 'v'), 4);
		assert_eq!(wp_dist('b', 'r'), 2);
		assert_eq!(wp_dist('g', 'y'), 5);
    }

	#[test]
    fn test_get_colors_by_dist() {
		assert_eq!(get_colors_by_dist('r'), vec!('r', 'v', 'b', 'g', 'y', 'o'));
		assert_eq!(get_colors_by_dist('y'), vec!('y', 'o', 'r', 'v', 'b', 'g'));
	}

}
