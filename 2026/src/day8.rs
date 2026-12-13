use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug)]
struct Password {
	seed: String,
	start: usize,
	length: usize
}

#[aoc_generator(day8)]
fn input_generator(input: &str) -> Result<Password> {
    let mut iter = input.lines();
	let seed = iter.next().unwrap().strip_prefix("Seed: ").unwrap().to_string();
	let start = iter.next().unwrap().strip_prefix("Password start: ").unwrap().parse()?;
	let length = iter.next().unwrap().strip_prefix("Password length: ").unwrap().parse()?;
	Ok(Password{ seed, start, length })
}

fn get_last_complete_round(n: usize) -> usize {
	let r = ((8 * n + 1) as f64).sqrt();
	((r - 1.0) / 2.0).floor() as usize
}

fn get_previous_loc(n: usize, start_len: usize) -> usize {
	let last_n = get_last_complete_round(n - start_len);
	let last_n_sum = last_n * (last_n + 1) / 2;
	let pointer = last_n + 1;
	let remainder = n - start_len - last_n_sum;
	// println!("last complete n: {}", last_n);
	// println!("last complete n sum: {}", last_n_sum);
	// println!("pointer is at: {}", pointer);
	// println!("remainder is {}", remainder);

	if remainder == 0 {
		last_n
	} else {
		(2*pointer - 1) - (remainder - 1)
	}

}

fn get_char_from_start(n: usize, start_len: usize) -> usize {
	let mut pos = n;
	while pos > start_len {
		//println!("{}", pos);
		pos = get_previous_loc(pos, start_len);
	}
	pos
}

#[aoc(day8, part1)]
fn part1(input: &Password) -> String {
	let len: usize = input.start + input.length;
	let mut password: Vec<char> = Vec::with_capacity(len);
	password.extend(input.seed.chars());

	let mut round = 0;
	while password.len() < len {
		let old_len = password.len();

		let end = 2*round + 1;
		password.extend_from_within(round..end);
		// now reverse the newly appended characters
		password[old_len..].reverse();
		
		round += 1;
		//println!("{:?}", password.iter().collect::<String>());
	}

	//println!("{:?}", password.iter().collect::<String>());
	//println!("{:?}", password.len());
	password[(input.start - 1)..(len - 1)].iter().collect()
}

#[aoc(day8, part2)]
fn part2(input: &Password) -> String {
	let &Password{ref seed, start, length} = input;
	
	let shifted_start = 100000000000000 + start;

	let mut answer: Vec<char> = Vec::new();
	for n in shifted_start..shifted_start+length	 {
		let p = get_char_from_start(n, seed.len());
		answer.push(seed.chars().nth(p-1).unwrap());
	}
	
	answer.into_iter().collect::<String>()
}

#[cfg(test)]
mod tests {
    use crate::day8::{Password, get_char_from_start, get_last_complete_round, get_previous_loc, part1};

    #[test]
    fn test_part_1() {
		let input = Password {
			seed:  "abcde".to_string(),
			start: 60,
			length: 8 
		};
		assert_eq!(part1(&input), "dceacbed");

		let input = Password {
			seed:  "abcde".to_string(),
			start: 100+60,
			length: 8 
		};
		assert_eq!(part1(&input), "dcbedcca");
    }

#[test]
    fn test_complete_rounds() {
		assert_eq!(get_last_complete_round(10_usize.pow(14)), 14_142_135);
		assert_eq!(get_last_complete_round(6), 3);
		assert_eq!(get_last_complete_round(1), 1);
	}

	#[test]
	fn test_previous_loc() {
		assert_eq!(get_previous_loc(7, 5), 3);
		assert_eq!(get_previous_loc(9, 5), 5);
		assert_eq!(get_previous_loc(14, 5), 5);
	}

	#[test]
	fn test_get_character_from_start() {
		assert_eq!(get_char_from_start(160, 5), 4);
	}
}

// 12345
// 12345 1 => 1
// 12345 132 => 1 + 2
// 12345 132543 => 1 + 2 + 3
// 12345 1325433154 => 1 + 2 + 3 + 4

// pos 14 on start len 5 should be 5
// (14 - 5) = 9 so last complete n is 3 which has sum 6;
// that means we are (9-6)=3 into round 4 which is character 4 5 6 7 reversed

// pos 9 on start len 5 is 5
// (9 - 5) = 4 so last complete n is 2 which has sum 3;
// that means we are (4-3)=1 into round 3 which is character 3 4 5 reversed

// pos 7 on start len 5 is 3
// (7 - 5) = 2 so last complete n is 1 which has sum 1;
// that means we are (2-1)=1 into round 2 which is character 2 3 reversed

// pos 6 on start len 5 should be 1
// (6 - 5) = 1 so last complete n is 1 which has sum 1;
// that means we are (1-1)=0 into round 2

// pos 8 on start len 5 should be 2
// (8 - 5) = 3 so last complete n is 2 which has sum 3;
// that means we are (3-3)=0 into round 3


// round 1: pointer at 1 take 1 and reverse
// round 2: pointer at 2 take 2 and reverse
// round 3: pointer at 3 take 3 and reverse
// round 4: pointer at 4 take 4 and reverse

// after one complete round pointer is at 2;

// pointer will be at (S_LAST + 1); take S_LAST + 1 characters and reverse; take (n - o - S_LAST) characters
// 2*S_LAST + 2 - (n - o - S_LAST) = 3*S_LAST + 2 - n - o
