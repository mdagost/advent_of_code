use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
	Wall,
	Space
}

#[derive(Debug, Clone)]
struct Room {
	name: char,
	recursive: Vec<Vec<char>>,
	mundane: Vec<Vec<Tile>>
}

impl Room {
	fn parse_recursive(s: &str) -> Vec<Vec<char>> {
		s.lines()
		.map(|line| {
			line.chars().collect()
		}).collect()
	}

	fn parse_mundane(s: &str) -> Vec<Vec<Tile>> {
		s.lines()
		.map(|line| {
			line.chars()
			.map(|c| {
				match c {
					'#' => Tile::Wall,
					'.' => Tile::Space,
					_ => panic!("Unknown type of tile!!")
				}
			}).collect()
		}).collect()
	}
}

type Map = HashMap<char, Room>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Dir {N, S, E, W}

impl Dir {
	fn delta(self) -> (isize, isize) {
		match self {
			Dir::N => (-1, 0),
			Dir::S => (1, 0),
			Dir::E => (0, -1),
			Dir::W => (0, 1)
		}
	}
}

type Pos = (usize, usize);

impl Add<Dir> for Pos {
	type Output = Option<Pos>;

	fn add(self, dir: Dir) -> Self::Output {
		let (dr, dc) = dir.delta();
		Some((self.0.checked_add_signed(dr)?, self.1.checked_add_signed(dc)?))
	}
}
// fn neighbors(p: Pos, region: &Region) -> Vec<Pos> {
// 	//println!("Getting neighbors for {:?}", p);
// 	let mut ns: Vec<Pos> = Vec::new();
// 	for d in [Dir::N, Dir::S, Dir::E, Dir::W] {
// 		if let Some(np) = p + d {
// 			//println!("\tChecking {:?}", np);
// 			if matches!(region.get(&np), Some(Area::Path) | Some(Area::Shelter)) {
// 				//println!("\tOkay");
// 				ns.push(np);
// 			}
// 		}
// 	}
// 	//println!("\t{:?}", ns);
// 	ns
// }

fn get_prev(p: Pos, size: Pos) -> (Pos, Pos) {
	let (row, col) = p;
	let (n_rows, n_cols) = size;
	
	let (row_q, row_r) = (row / n_rows, row % n_rows);
	let (col_q, col_r) = (col / n_cols, col % n_cols);
	
	let prev_tile = (row_q, col_q);
	let pos_in_prev_tile = (row_r, col_r);

	(prev_tile, pos_in_prev_tile)
}

// take a position in room r and get what it "is"
// by working backward to the maps before it
// rounds is the number of recursive rounds applied
// before the mundane expansion
fn get_cell(p: Pos, m: &Map, recursive_rounds: usize) -> Tile {
	let (_, r) = m.iter().next().unwrap();
	let (n_rows, n_cols) = (r.mundane.len(), r.mundane[0].len());
	
	let mut stack: Vec<(Pos, Pos)> = Vec::with_capacity(recursive_rounds + 1);
	let mut cur = p;
    for _ in 0..=recursive_rounds {
        let (prev_room, pos_in_prev) = get_prev(cur, (n_rows, n_cols));
        stack.push((prev_room, pos_in_prev));
        cur = prev_room;
    }
    debug_assert_eq!(cur, (0, 0)); // must have reached the single top-level room

    let mut room = 'T';
    for &(_, pos) in stack[1..].iter().rev() {
        room = m[&room].recursive[pos.0][pos.1];
    }
    m[&room].mundane[stack[0].1 .0][stack[0].1 .1]
}

#[aoc_generator(day12)]
fn input_generator(input: &str) -> Result<Map> {
    Ok(
		input.split("\n\n\n")
		.map(|r| {
			let (name, recursive, mundane) = r.split("\n\n").collect_tuple().unwrap();
			let name: char = name
		    .strip_prefix("Room \"").unwrap()
		    .strip_suffix("\":").unwrap()
		    .chars().next().unwrap();
			(name, Room{
				name: name,
				recursive: Room::parse_recursive(recursive),
				mundane: Room::parse_mundane(mundane)
			})
		})
		.collect()
	)
}

#[aoc(day12, part1)]
fn part1(input: &Map) -> i32 {
	let (_, r) = input.iter().next().unwrap();
	let (n_rows, n_cols) = (r.mundane.len(), r.mundane[0].len());

	println!("Dealing with rooms of dimension {}x{}", n_rows, n_cols);
	let full_size = n_rows * n_rows.pow(8) * n_rows;
	println!("Full size map after 8 expansions would be {full_size}x{full_size}");
	
	let mut starts: HashSet<Pos> = HashSet::new();
	for r in 0..full_size {
		//println!("{:?}", (r, 0));
		if get_cell((r, 0), input, 8) == Tile::Space {
			starts.insert((r, 0));
		}
	}

	println!("{} starting positions.", starts.len());

	10
}

#[aoc(day12, part2)]
fn part2(_input: &Map) -> i32 {
	10
}

#[cfg(test)]
mod tests {
	use super::*;

	fn setup() -> Map {
		input_generator(
			"Room \"T\":\n\
			\n\
			92tt9\n\
			2929t\n\
			TTt2T\n\
			ttt29\n\
			99t9t\n\
			\n\
			##.##\n\
			##..#\n\
			..#..\n\
			#...#\n\
			##.##\n\
			\n\
			\n\
			Room \"t\":\n\
			\n\
			t9tt9\n\
			9t2tt\n\
			t9t9t\n\
			tt22t\n\
			9tt29\n\
			\n\
			##.##\n\
			##..#\n\
			..#..\n\
			#..##\n\
			##.##\n\
			\n\
			\n\
			Room \"9\":\n\
			\n\
			92229\n\
			ttt9t\n\
			t2ttt\n\
			t9t29\n\
			9tt9t\n\
			\n\
			##.##\n\
			###.#\n\
			..#..\n\
			#.###\n\
			##.##\n\
			\n\
			\n\
			Room \"2\":\n\
			\n\
			92299\n\
			222t2\n\
			222t2\n\
			9t222\n\
			29229\n\
			\n\
			##.##\n\
			#..##\n\
			..#..\n\
			##..#\n\
			##.##\n"
		).unwrap()
	}

	#[test]
    fn test_get_cell() {
		let map = setup();
		assert_eq!(get_cell((2, 3), &map, 1), Tile::Space);
		assert_eq!(get_cell((3, 4), &map, 1), Tile::Wall);
		assert_eq!(get_cell((3, 8), &map, 1), Tile::Space);
		assert_eq!(get_cell((11, 11), &map, 1), Tile::Wall);

		assert_eq!(get_cell((2, 3), &map, 8), Tile::Space);
		assert_eq!(get_cell((3, 4), &map, 8), Tile::Wall);
		assert_eq!(get_cell((3, 8), &map, 8), Tile::Space);
		assert_eq!(get_cell((11, 11), &map, 8), Tile::Wall);
		assert_eq!(get_cell((25, 30), &map, 8), Tile::Wall);
		assert_eq!(get_cell((25, 32), &map, 8), Tile::Space);
    }

}
