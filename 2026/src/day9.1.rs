use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::fmt;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
	Obstruction,
	Damaged,
	Vertical,
	Horizontal,
	UpperLeftCorner,
	UpperRightCorner,
	LowerLeftCorner,
	LowerRightCorner
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Obstruction => write!(f, "#"),
            Tile::Damaged => write!(f, "."),
            Tile::Vertical => write!(f, "|"),
            Tile::Horizontal => write!(f, "-"),
            Tile::UpperLeftCorner => write!(f, "F"),
            Tile::UpperRightCorner => write!(f, "7"),
            Tile::LowerLeftCorner => write!(f, "L"),
            Tile::LowerRightCorner => write!(f, "J"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Dir {
	Up,
	Down,
	Left,
	Right
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Conn {
	Connected,
	Disconnected
}

fn pair(x: Dir, y: Dir) -> (Dir, Dir) {
	if x <= y { (x, y) } else { (y, x) }
}

fn fix_damaged(conn1: Dir, conn2: Dir) -> Tile {
	match pair(conn1, conn2) {
		(Dir::Up, Dir::Down) => Tile::Vertical,
		(Dir::Up, Dir::Left) => Tile::LowerRightCorner,
		(Dir::Up, Dir::Right) => Tile::LowerLeftCorner,
		(Dir::Down, Dir::Left) => Tile::UpperRightCorner,
		(Dir::Down, Dir::Right) => Tile::UpperLeftCorner,
		(Dir::Left, Dir::Right) => Tile::Horizontal,
		_ => panic!("Unrecognized pairing of directions!!")
	}
}

#[aoc_generator(day9)]
fn input_generator(input: &str) -> Result<Vec<Vec<Tile>>> {
    Ok(input
	.lines()
	.map(|line| {
		line
		.chars()
		.map(|c| {
			match c {
				'#' => Tile::Obstruction,
            	'.' => Tile::Damaged,
            	'|' => Tile::Vertical,
            	'-' => Tile::Horizontal,
            	'F' => Tile::UpperLeftCorner,
            	'7' => Tile::UpperRightCorner,
            	'L' => Tile::LowerLeftCorner,
            	'J' => Tile::LowerRightCorner,
				_ => panic!("Unrecognized grid character {}!!", c)
			}
		})
		.collect()
	})
	.collect())
}

fn diplay_grid(grid: &Vec<Vec<Tile>>) {
	for row in grid {
		for col in row {
			print!("{}", col);
		}
		print!("\n");
	}
}

fn score(row: usize, col: usize, tile: Tile) -> i32 {
	let base = match tile {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::UpperLeftCorner => 5,
            Tile::UpperRightCorner => 7,
            Tile::LowerLeftCorner => 11,
            Tile::LowerRightCorner => 13,
			_ => 0
        };

	base as i32 * (1 + row + col * 1000) as i32
}

fn score_grid(grid: &[Vec<Tile>]) -> i32 {
	grid.iter()
	.enumerate()
	.flat_map(|(row, r)| {
		r.iter()
		.enumerate()
		.map(move |(col, tile)| score(row, col, *tile))
	})
	.sum()
}

fn neighbors(row_n: usize, col_n: usize, grid: &[Vec<Tile>]) -> Vec<(usize, usize, Dir, Conn)> {
	let mut ns: Vec<(usize, usize, Dir, Conn)> = Vec::new();
	let n_rows = grid.len();
	let n_cols = grid[0].len();

	if row_n > 0 {
		let row = row_n - 1;
		let col = col_n;
		if matches!(
			grid[row][col],
			Tile::Vertical | Tile::LowerRightCorner | Tile::LowerLeftCorner
		) {
			ns.push((row, col, Dir::Up, Conn::Connected));
		} else {
			ns.push((row, col, Dir::Up, Conn::Disconnected));
		}
	}
	if row_n + 1 < n_rows {
		let row = row_n + 1;
		let col = col_n;
		if matches!(
			grid[row][col],
			Tile::Vertical | Tile::UpperRightCorner | Tile::UpperLeftCorner
		) {
			ns.push((row, col, Dir::Down, Conn::Connected));
		} else {
			ns.push((row, col, Dir::Down, Conn::Disconnected));
		}
	}
	if col_n > 0 {
		let row = row_n;
		let col = col_n - 1;
		if matches!(
			grid[row][col],
			Tile::Horizontal | Tile::LowerRightCorner | Tile::UpperRightCorner
		) {
			ns.push((row, col, Dir::Left, Conn::Connected));
		} else {
			ns.push((row, col, Dir::Left, Conn::Disconnected));
		}
	}
	if col_n + 1 < n_cols {
		let row = row_n;
		let col = col_n + 1;
		if matches!(
			grid[row][col],
			Tile::Horizontal | Tile::LowerLeftCorner | Tile::UpperLeftCorner
		) {
			ns.push((row, col, Dir::Right, Conn::Connected));
		} else {
			ns.push((row, col, Dir::Right, Conn::Disconnected));
		}
	}
	ns
}

#[aoc(day9, part1)]
fn part1(input: &Vec<Vec<Tile>>) -> i32 {
	diplay_grid(input);

	let mut grid = input.clone();
	let n_rows = grid.len();
	let n_cols = grid[0].len();
	let mut good: HashSet<(usize, usize)> = HashSet::new();

	// get an initial list of all the non-damaged traces
	for row_n in 0..n_rows {
		for col_n in 0..n_cols {
			if grid[row_n][col_n] != Tile::Damaged {
				good.insert((row_n, col_n));
		}
	}
}

	let mut updated = 1;
	while updated > 0 {
		updated = 0;
		for row_n in 0..n_rows {
			for col_n in 0..n_cols {
				// see if the tile is damaged...
				if !good.contains(&(row_n, col_n)) {
					let ns = neighbors(row_n, col_n, &grid);

					// see which neighbors are already connected
					let conn_ns: Vec<&Dir> = ns.iter()
					.filter(|(_, _, _, conn)| {
						*conn == Conn::Connected
					})
					.map(|(_, _, dir, _)| dir)
					.collect();

					// and which disconnected neighbors are damaged
					let damaged_ns: Vec<&Dir> = ns.iter()
					.filter(|(row, col, _, conn)| {
						*conn == Conn::Disconnected && grid[*row][*col] == Tile::Damaged
					})
					.map(|(_, _, dir, _)| dir)
					.collect();

					println!("Examining {},{} with neighbors {:?}", row_n, col_n, ns);
					println!("\tConnected: {:?}", conn_ns);
					println!("\tDisconnected and damaged: {:?}", damaged_ns);

					// corner
					if ns.len() == 2 {
						let fixed = fix_damaged(ns[0].2, ns[1].2);
						println!("Updating {},{} to {}", row_n, col_n, fixed);
						grid[row_n][col_n] = fixed;
						// we're good now
						good.insert((row_n, col_n));
						updated += 1;
					}
				}
			}
		}
		diplay_grid(&grid);
		println!("\n");
	}

	score_grid(&grid)
}

#[aoc(day9, part2)]
fn part2(input: &Vec<Vec<Tile>>) -> i32 {
	10
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
    fn test_score() {
		assert_eq!(score(25, 2, Tile::LowerRightCorner), 26338);

		let input = input_generator(
			"F-7\n\
			|#|\n\
			L-J"
		).unwrap();
		assert_eq!(score_grid(&input), 50104);

		let input = input_generator(
			"F7F-.....7\n\
			|||F..|L..\n\
			..||FJL-..\n\
			...LJF-..J\n\
			L..7#L..-7\n\
			F..JF-.F7|\n\
			|F7#L..|||\n\
			|||F...JLJ\n\
			||||..---7\n\
			LJLJL----J"
		).unwrap();
		assert_eq!(score_grid(&input), 1853455);
    }

	#[test]
    fn test_neighbors() {
		let input = input_generator(
			"F-7\n\
			|#|\n\
			L-J"
		).unwrap();
		assert_eq!(neighbors(0, 0, &input).len(), 2);
		assert_eq!(neighbors(0, 1, &input).len(), 3);
		assert_eq!(neighbors(1, 1, &input).len(), 4);
	}

}
