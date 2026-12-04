use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::HashSet;


#[aoc_generator(day4)]
fn input_generator(input: &str) -> Result<Vec<String>> {
    Ok(input
		.lines()
		.map(String::from)
		.collect()
	)
}

fn works_with_q(p: &str, target: &str) -> bool {
	let mut p: Vec<char> = p.chars().collect();
	
	// walk the target;  if the prefix has a ?
	// in that slot, lock it and keep going
	for (i, tc) in target.chars().enumerate() {
		let j = i % p.len();
		if p[j] == '?' {
            p[j] = tc; // lock the wildcard
        } else if p[j] != tc && tc != '?' {
			return false;
        }
    }
	true
}

fn get_chunks_of_size(s: &str, size: usize) -> HashSet<String> {
	let chars: Vec<char> = s.chars().collect();
	let skip_q = chars.first().is_some_and(|&c| c != '?');

    chars
    .windows(size)
    .filter(|w| !(skip_q && w[0] == '?'))
    .map(|w| w.iter().collect())
    .collect()
}

fn get_shortest(s: &str) -> i32 {
	// distinct non-? characters
	let dnqs = s.chars().filter(|&c| c != '?').collect::<HashSet<char>>().len();

	if dnqs == 0 {
		return 1 as i32;
	}

	let mut len = dnqs;
	while len < s.len() {
		let chunks = get_chunks_of_size(s, len);
		for prefix in chunks {
			if works_with_q(&prefix, s) {
				return len as i32;
			}
		}
		len += 1;
	}
	len as i32
}

#[aoc(day4, part1)]
fn part1(input: &Vec<String>) -> i32 {
	let mut total_length = 0;
	for s in input {
		let shortest = get_shortest(s);
		println!("Shortest for {} is {}", s, shortest);
		total_length += shortest;
	}
	// 8118 is too low
	total_length
}

#[aoc(day4, part2)]
fn part2(input: &Vec<String>) -> i32 {
	let target = input.concat();
	//println!("{}", target);
	let shortest = get_shortest(&target);
	shortest
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_works_with_q() {
		assert!(works_with_q("o??v?", "o??v???y"))
	}

	#[test]
	fn test_shortest() {
		assert_eq!(get_shortest("rgbrgbrgbr"), 3);
		assert_eq!(get_shortest("?rv"), 2);
		assert_eq!(get_shortest("o??v???y"), 5);
		assert_eq!(get_shortest("??bg?v??"), 4);
		assert_eq!(get_shortest("??b?????"), 1);
		assert_eq!(get_shortest("???"), 1);
		assert_eq!(get_shortest("???y?o??"), 3);
		assert_eq!(get_shortest("?????y?g"), 3);
	}

}
