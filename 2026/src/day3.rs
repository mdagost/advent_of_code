use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use std::collections::{BTreeSet, HashSet};

type Tree = (i32, i32);

#[aoc_generator(day3)]
fn input_generator(input: &str) -> Result<Vec<Vec<Tree>>> {
    Ok(input
		.lines()
		.enumerate()
		.map(|(row, line)| {
			line
			.chars()
			.enumerate()
			.filter_map(|(col, c)| {
				if c == '#' {
					Some((row as i32, col as i32))
				} else {
					None
				}
			}).collect()
		})
		.collect())
}

fn complete_square(t1: Tree, t2: Tree, trees: &HashSet<Tree>) -> bool {
	// trees come from the same row
	assert!(t1.0 == t2.0);
	let dist = (t1.1 - t2.1).abs();

	// only count downward not up so we don't double count
	let completion_1_1 = trees.contains(&(t1.0 + dist, t1.1));
	let completion_1_2 = trees.contains(&(t2.0 + dist, t2.1));

	completion_1_1 && completion_1_2

}

type Square = BTreeSet<Tree>;

fn dist2(t1: &Tree, t2: &Tree) -> i32 {
	(t1.0 - t2.0).pow(2) + (t1.1 - t2.1).pow(2)
}

fn ok_square(s: &Square) -> bool {
	// diagonals need to be the same to not be a rhombus
	let dists = s
	.iter()
	.array_combinations()
	.map(|[t1, t2]| dist2(t1, t2))
	.collect::<HashSet<i32>>();

	dists.len() <= 2
}

fn complete_square_diag(t1: Tree, t2: Tree, trees: &HashSet<Tree>) -> Vec<Square> {
	let mut squares = Vec::new();

	let v_dist = (t1.0 - t2.0).abs();
	let h_dist = (t1.1 - t2.1).abs();
	//println!("{:?}, {:?}", v_dist, h_dist);
		
	let completion_2_1 = trees.contains(&(t1.0 + h_dist, t1.1 + v_dist));
	let completion_2_2 = trees.contains(&(t2.0 + h_dist, t2.1 + v_dist));
	//println!("{:?}, {:?}", completion_2_1, completion_2_2);
	if completion_2_1 && completion_2_2 {
		let square: BTreeSet<Tree> = BTreeSet::from([
				t1, t2,
				(t1.0 + h_dist, t1.1 + v_dist),
				(t2.0 + h_dist, t2.1 + v_dist)
			]);
		if square.len() == 4 && ok_square(&square) {
			squares.push(square);
		}
	}
	//println!("{:?}", squares);
	squares
}

#[aoc(day3, part1)]
fn part1(input: &Vec<Vec<Tree>>) -> i32 {
	let mut trees = HashSet::new();
	for row in input {
		for t in row {
			trees.insert(*t);
		}
	}

	//println!("{:?}", trees);

	let mut squares = 0;
	for row in input {
		squares += row
		.iter()
		.array_combinations()
		.filter(|&[t1, t2]| {
			complete_square(*t1, *t2, &trees)
		})
		.collect::<Vec<[&Tree; 2]>>()
		.len();
	}
	squares as i32
}

#[aoc(day3, part2)]
fn part2(input: &Vec<Vec<Tree>>) -> i32 {
	let mut trees = HashSet::new();
	for row in input {
		for t in row {
			trees.insert(*t);
		}
	}

	trees
	.iter()
	.array_combinations()
	.flat_map(|[t1, t2]| complete_square_diag(*t1, *t2, &trees))
	.collect::<BTreeSet<Square>>()
	.len() as i32
}

#[cfg(test)]
mod tests {
	use super::*;

	fn setup() -> HashSet<Tree> {
		let mut trees = HashSet::new();
		trees.insert((0, 0));
		trees.insert((0, 4));
		trees.insert((4, 0));
		trees.insert((4, 4));
		trees
	}

	fn setup_diag() -> HashSet<Tree> {
		let mut trees = HashSet::new();
		trees.insert((0, 1));
		trees.insert((1, 4));
		trees.insert((3, 0));
		trees.insert((4, 3));
		trees
	}

    #[test]
    fn test_complete_square() {
		let trees = setup();	
		assert!(complete_square((0, 0), (0, 4), &trees));
		assert!(!complete_square((0, 0), (0, 3), &trees));
		assert!(!complete_square((0, 1), (0, 4), &trees));
		assert!(!complete_square((4, 0), (4, 4), &trees));
    }

	#[test]
	fn test_complete_square_diag() {
		let trees = setup_diag();	
		assert!(!complete_square_diag((0, 1), (1, 4), &trees));
    }


}
