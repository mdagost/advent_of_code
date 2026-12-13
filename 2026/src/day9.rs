use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::fmt;
use std::collections::HashMap;
use std::ops::Add;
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

impl Tile {
	fn conn_dirs(&self) -> &'static [Dir] {
		match self {
			Tile::Vertical => &[Dir::Up, Dir::Down],
			Tile::Horizontal => &[Dir::Left, Dir::Right],
			Tile::UpperLeftCorner => &[Dir::Down, Dir::Right],
			Tile::UpperRightCorner => &[Dir::Down, Dir::Left],
			Tile::LowerLeftCorner => &[Dir::Up, Dir::Right],
			Tile::LowerRightCorner => &[Dir::Up, Dir::Left],
			_ => &[],
		}
	}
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

type Pos = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Dir {
	Up,
	Down,
	Left,
	Right
}

impl Dir {
	const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

	fn delta(self) -> (isize, isize) {
		match self {
			Dir::Up => (-1, 0),
			Dir::Down => (1, 0),
			Dir::Left => (0, -1),
			Dir::Right => (0, 1)
		}
	}

	fn opposite(self) -> Dir {
		match self {
			Dir::Up => Dir::Down,
			Dir::Down => Dir::Up,
			Dir::Left => Dir::Right,
			Dir::Right => Dir::Left
		}
	}
}

impl Add<Dir> for Pos {
	type Output = Option<Pos>;

	fn add(self, dir: Dir) -> Self::Output {
		let (dr, dc) = dir.delta();
		Some((self.0.checked_add_signed(dr)?, self.1.checked_add_signed(dc)?))
	}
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

#[derive(Debug, Clone)]
struct Node {
	tile: Tile,
	conns: HashMap<Dir, Option<Pos>>
}

type Grid = HashMap<Pos, Node>;

fn _propagate(grid: &mut Grid) -> bool {
	loop {
		let mut changed = false;

		let damaged: Vec<Pos> = grid
			.iter()
			.filter(|(_, n)| n.tile == Tile::Damaged)
			.map(|(&p, _)| p)
			.collect();

		for &pos in &damaged {
			changed |= constrain_damaged(grid, pos);
		}

		// contradiction: a damaged tile that can't have two links anymore
        if damaged.iter().any(|p| grid[p].conns.len() < 2) {
            return false;
        }

		for &pos in &damaged {
    		// re-read: an earlier fix this round may have pruned this tile
		    let conns: Vec<Dir> = grid[&pos].conns.keys().copied().collect();
		    match conns[..] {
        		[a, b] => {
            		set_tile(grid, pos, fix_damaged(a, b));
            		changed = true;
        		}
        		[] | [_] => return false, // pruned below two links: dead end
        		_ => {}                   // still undecided
    		}
		}

		if !_consistent(grid) {
            return false;
        }
        if !changed {
            return true;
        }
	}
}

fn _solve(mut grid: Grid) -> Option<Grid> {
    if !_propagate(&mut grid) {
        return None;
    }

    // branch on the most constrained unresolved tile
    let Some(pos) = grid.iter()
        .filter(|(_, n)| n.tile == Tile::Damaged)
        .min_by_key(|(_, n)| n.conns.len())
        .map(|(&p, _)| p)
    else {
    	return if _is_single_loop(&grid) { Some(grid) } else { None };
    };

    let dirs: Vec<Dir> = grid[&pos].conns.keys().copied().collect();
    for i in 0..dirs.len() {
        for j in (i + 1)..dirs.len() {
            let mut next = grid.clone();                      // "undo" = drop the clone
            set_tile(&mut next, pos, fix_damaged(dirs[i], dirs[j]));
            if let Some(sol) = _solve(next) {
                return Some(sol);
            }
        }
    }
    None
}

/// Sizes of every closed loop made purely of resolved tiles.
fn _closed_loops(grid: &Grid) -> Vec<usize> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for (&start, n) in grid {
        if n.tile == Tile::Damaged || n.conns.is_empty() || seen.contains(&start) {
            continue;
        }
        let (mut stack, mut size, mut closed) = (vec![start], 0, true);
        seen.insert(start);

        while let Some(p) = stack.pop() {
            size += 1;
            for &d in grid[&p].conns.keys() {
				// off the grid, or past the far edge, counts as an open end
        		match (p + d).and_then(|q| grid.get(&q).map(|m| (q, m))) {
            		Some((q, m)) if m.tile != Tile::Damaged => {
                		if seen.insert(q) {
                    		stack.push(q);
                		}
            		}
            		_ => closed = false,
        		}
			}
        }
        if closed {
            out.push(size);
        }
    }
    out
}

fn _total_pipes(grid: &Grid) -> usize {
    grid.values().filter(|n| !n.conns.is_empty()).count()
}

/// Mid-search: reject loops that close before covering everything.
fn _consistent(grid: &Grid) -> bool {
    // local rule: every link of a resolved tile must be mutual
    for (&p, n) in grid {
        if n.tile == Tile::Damaged {
            continue;
        }
		let mut have: Vec<Dir> = n.conns.keys().copied().collect();
		let mut want: Vec<Dir> = n.tile.conn_dirs().to_vec();
		have.sort();
		want.sort();
		if have != want {
		    return false;
		}
        for &d in n.conns.keys() {
            let Some(q) = p + d else { return false };      // points off the grid
            let Some(m) = grid.get(&q) else { return false };
            if !m.conns.contains_key(&d.opposite()) {
                return false;                               // neighbor doesn't link back
            }
        }
    }

    // global rule: no loop may close early
    let total = _total_pipes(grid);
    _closed_loops(grid).iter().all(|&len| len == total)
}

/// Leaf: exactly one loop, covering every pipe tile.
fn _is_single_loop(grid: &Grid) -> bool {
    _closed_loops(grid) == vec![_total_pipes(grid)]
}

fn empty_like(n_rows: usize, n_cols: usize) -> Grid {
 	let mut grid: Grid = HashMap::new();
	for row in 0..n_rows {
		for col in 0..n_cols {
			let mut conns: HashMap<Dir, Option<Pos>> = HashMap::new();
			let pos = (row, col);
			if let Some(_) = pos + Dir::Up {
				conns.insert(Dir::Up, None);
			}
			if let Some(p) = pos + Dir::Down && p.0 < n_rows {
				conns.insert(Dir::Down, None);
			}
			if let Some(p) = pos + Dir::Right && p.1 < n_cols {
				conns.insert(Dir::Right, None);
			}
			if let Some(_) = pos + Dir::Left {
				conns.insert(Dir::Left, None);
			}
			grid.insert(pos, Node{ tile: Tile::Damaged, conns: conns});
		}
	}
	grid
}

fn to_grid(map: &Grid) -> Vec<Vec<Tile>> {
	let mut entries: Vec<(&Pos, &Node)> = map.iter().collect();
	entries.sort_by_key(|(pos, _)| **pos);

	let mut grid: Vec<Vec<Tile>> = Vec::new();
	for (&(row, _), node) in entries {
		if grid.len() <= row {
			grid.resize_with(row + 1, Vec::new);
		}
		grid[row].push(node.tile.clone());
	}
	grid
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

fn _display_grid(grid: &Vec<Vec<Tile>>) {
	for row in grid {
		for col in row {
			print!("{}", col);
		}
		print!("\n");
	}
}

fn score(row: usize, col: usize, tile: Tile) -> i64 {
	let base = match tile {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::UpperLeftCorner => 5,
            Tile::UpperRightCorner => 7,
            Tile::LowerLeftCorner => 11,
            Tile::LowerRightCorner => 13,
			_ => 0
        };

	base as i64 * (1 + row + col * 1000) as i64
}

fn score_grid(grid: &Vec<Vec<Tile>>) -> i64 {
	grid.iter()
	.enumerate()
	.flat_map(|(row, r)| {
		r.iter()
		.enumerate()
		.map(move |(col, tile)| score(row, col, *tile))
	})
	.sum()
}

fn remove_link(grid: &mut Grid, pos: Pos, dir: Dir) {
	grid.get_mut(&pos).unwrap().conns.remove(&dir);
	if let Some(np) = pos + dir {
		if let Some(n) = grid.get_mut(&np) {
			n.conns.remove(&dir.opposite());
		}
	}
}

/// Two confirmed links on a damaged tile means every other side is ruled out.
/// Returns true if anything was pruned.
fn constrain_damaged(grid: &mut Grid, pos: Pos) -> bool {
	let node = &grid[&pos];
	if node.tile != Tile::Damaged {
		return false;
	}

	let confirmed = node.conns.values().filter(|l| l.is_some()).count();
	if confirmed != 2 || node.conns.len() == 2 {
		return false;
	}

	let unknown: Vec<Dir> = node
		.conns
		.iter()
		.filter(|(_, l)| l.is_none())
		.map(|(&d, _)| d)
		.collect();

	for dir in unknown {
		remove_link(grid, pos, dir);
	}
	true
}

fn set_tile(grid: &mut Grid, pos: Pos, tile: Tile) {
	grid.get_mut(&pos).unwrap().tile = tile;
	if tile == Tile::Damaged {
		return; // unknown: constrains nothing
	}

	let conn_dirs = tile.conn_dirs();

	// rule out the closed sides, on both ends
	for dir in Dir::ALL.into_iter().filter(|d| !conn_dirs.contains(d)) {
		grid.get_mut(&pos).unwrap().conns.remove(&dir);

		if let Some(np) = pos + dir {
			if let Some(n) = grid.get_mut(&np) {
				n.conns.remove(&dir.opposite());
			}
		}
	}

	// confirm the open sides, on both ends
	for &dir in conn_dirs {
		let Some(np) = pos + dir else { continue };
		if !grid.contains_key(&np) {
			continue; // pipe pointing off the grid
		}

		if let Some(slot) = grid.get_mut(&pos).unwrap().conns.get_mut(&dir) {
			*slot = Some(np);
		}
		if let Some(slot) = grid.get_mut(&np).unwrap().conns.get_mut(&dir.opposite()) {
			*slot = Some(pos);
		}
	}
}

#[aoc(day9, part1)]
fn part1(input: &Vec<Vec<Tile>>) -> i64 {
	//display_grid(&input);

	let n_rows = input.len();
	let n_cols = input[0].len();
	let mut grid: Grid = empty_like(n_rows, n_cols);

	for row in 0..n_rows {
		for col in 0..n_cols {
			set_tile(&mut grid, (row, col), input[row][col]);
		}
	}

	loop {
		let mut changed = false;

		let damaged: Vec<Pos> = grid
			.iter()
			.filter(|(_, n)| n.tile == Tile::Damaged)
			.map(|(&p, _)| p)
			.collect();

		// 1. prune damaged tiles that already have two confirmed links
		for &pos in &damaged {
			changed |= constrain_damaged(&mut grid, pos);
		}

		// 2. replace any damaged tile that is down to exactly two links
		let fixes: Vec<(Pos, Tile)> = damaged
			.iter()
			.filter_map(|&pos| {
				let conns: Vec<Dir> = grid[&pos].conns.keys().copied().collect();
				if let [a, b] = conns[..] {
					Some((pos, fix_damaged(a, b)))
				} else {
					None // can't fix it yet: leave it damaged
				}
			})
			.collect();

		changed |= !fixes.is_empty();
		for (pos, tile) in fixes {
			set_tile(&mut grid, pos, tile); // confirms/prunes the neighbors too
		}

		if !changed {
			break;
		}
	}

	//println!("\n");
	//display_grid(&to_grid(&grid));

	score_grid(&to_grid(&grid))
}

#[aoc(day9, part2)]
fn part2(input: &Vec<Vec<Tile>>) -> i64 {
	//display_grid(&input);

	match FastSolver::new(input).solve(input) {
        Some(sol) => {
            //display_grid(&sol);
            score_grid(&sol)
        }
        None => {
            println!("no solution");
            -1
        }
    }
}

// ---------------------------------------------------------------------------
// Fast solver: flat arrays + an undo trail instead of cloning a HashMap grid.
//
// Every cell owns two edges: `2*i` (to its right) and `2*i + 1` (below it).
// An edge is UNKNOWN, ON (pipe connects the two cells) or OFF.
// Rules:
//   * every non-obstruction cell has exactly two ON edges
//   * the ON edges form one loop: `end[x]` tracks, for the tip `x` of a
//     partial path, the cell at its other tip, so closing a loop early is
//     caught in O(1) instead of a flood fill.
// ---------------------------------------------------------------------------

const UNK: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

enum Undo {
	Edge(usize),        // edge was UNK before
	End(usize, usize),  // end[cell] had this old value
}

struct FastSolver {
	w: usize,
	h: usize,
	open: Vec<bool>,     // non-obstruction cells
	n_open: usize,
	edge: Vec<u8>,
	end: Vec<usize>,
	n_on: usize,
	trail: Vec<Undo>,
	queue: Vec<usize>,   // cells to re-check
}

impl FastSolver {
	fn new(input: &Vec<Vec<Tile>>) -> Self {
		let h = input.len();
		let w = input[0].len();
		let open: Vec<bool> = input.iter().flatten().map(|&t| t != Tile::Obstruction).collect();
		let n_open = open.iter().filter(|&&o| o).count();
		let mut s = FastSolver {
			w, h, open, n_open,
			edge: vec![UNK; 2 * w * h],
			end: (0..w * h).collect(),
			n_on: 0,
			trail: Vec::new(),
			queue: Vec::new(),
		};
		// edges off the grid or touching an obstruction can never be pipes
		for e in 0..s.edge.len() {
			match s.ends(e) {
				Some((a, b)) if s.open[a] && s.open[b] => {}
				_ => s.edge[e] = OFF,
			}
		}
		s
	}

	/// The two cells an edge joins, if it stays on the grid.
	fn ends(&self, e: usize) -> Option<(usize, usize)> {
		let a = e / 2;
		let (r, c) = (a / self.w, a % self.w);
		if e % 2 == 0 {
			(c + 1 < self.w).then(|| (a, a + 1))
		} else {
			(r + 1 < self.h).then(|| (a, a + self.w))
		}
	}

	/// The edge leaving cell `i` in direction `d`, if it stays on the grid.
	fn edge_of(&self, i: usize, d: Dir) -> Option<usize> {
		let (r, c) = (i / self.w, i % self.w);
		match d {
			Dir::Right => (c + 1 < self.w).then(|| 2 * i),
			Dir::Down => (r + 1 < self.h).then(|| 2 * i + 1),
			Dir::Left => (c > 0).then(|| 2 * (i - 1)),
			Dir::Up => (r > 0).then(|| 2 * (i - self.w) + 1),
		}
	}

	fn cell_edges(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
		Dir::ALL.into_iter().filter_map(move |d| self.edge_of(i, d))
	}

	fn set_end(&mut self, i: usize, v: usize) {
		self.trail.push(Undo::End(i, self.end[i]));
		self.end[i] = v;
	}

	/// Set an edge; false on contradiction.
	fn assign(&mut self, e: usize, v: u8) -> bool {
		if self.edge[e] != UNK {
			return self.edge[e] == v;
		}
		let (a, b) = self.ends(e).unwrap();
		if v == ON {
			let (ea, eb) = (self.end[a], self.end[b]);
			if ea == b && self.n_on + 1 != self.n_open {
				return false; // would close a loop that misses some cells
			}
			self.set_end(ea, eb);
			self.set_end(eb, ea);
			self.n_on += 1;
		}
		self.edge[e] = v;
		self.trail.push(Undo::Edge(e));
		self.queue.push(a);
		self.queue.push(b);
		true
	}

	fn undo_to(&mut self, len: usize) {
		while self.trail.len() > len {
			match self.trail.pop().unwrap() {
				Undo::Edge(e) => {
					if self.edge[e] == ON {
						self.n_on -= 1;
					}
					self.edge[e] = UNK;
				}
				Undo::End(i, old) => self.end[i] = old,
			}
		}
	}

	/// Apply forced moves until nothing changes; false on contradiction.
	fn propagate(&mut self) -> bool {
		while let Some(i) = self.queue.pop() {
			if !self.open[i] {
				continue;
			}
			let edges: Vec<usize> = self.cell_edges(i).collect();
			let on = edges.iter().filter(|&&e| self.edge[e] == ON).count();
			let unk: Vec<usize> = edges.iter().copied().filter(|&e| self.edge[e] == UNK).collect();

			if on > 2 || on + unk.len() < 2 {
				return false;
			}
			if on == 2 {
				for e in unk {
					if !self.assign(e, OFF) { return false; }
				}
			} else if on + unk.len() == 2 {
				for e in unk {
					if !self.assign(e, ON) { return false; }
				}
			} else if on == 1 {
				// an edge that would close a loop too early must be OFF
				for e in unk {
					let (a, b) = self.ends(e).unwrap();
					if self.end[a] == b && self.n_on + 1 != self.n_open {
						if !self.assign(e, OFF) { return false; }
					}
				}
			}
		}
		true
	}

	/// Next edge to guess: one at the tip of a path with the fewest options.
	fn choose(&self) -> Option<usize> {
		let mut best: Option<(usize, usize)> = None; // (score, edge)
		for i in 0..self.w * self.h {
			if !self.open[i] {
				continue;
			}
			let mut on = 0;
			let mut unk = Vec::new();
			for e in self.cell_edges(i) {
				match self.edge[e] {
					ON => on += 1,
					UNK => unk.push(e),
					_ => {}
				}
			}
			if unk.is_empty() {
				continue;
			}
			let score = unk.len() + if on == 1 { 0 } else { 10 };
			if best.map_or(true, |(s, _)| score < s) {
				best = Some((score, unk[0]));
				if score <= 2 {
					break; // can't do better than a binary choice
				}
			}
		}
		best.map(|(_, e)| e)
	}

	fn solve(mut self, input: &Vec<Vec<Tile>>) -> Option<Vec<Vec<Tile>>> {
		// pipes that are already in place fix all four of their edges
		for (r, row) in input.iter().enumerate() {
			for (c, &tile) in row.iter().enumerate() {
				let conn = tile.conn_dirs();
				if conn.is_empty() {
					continue;
				}
				let i = r * self.w + c;
				for d in Dir::ALL {
					let want = if conn.contains(&d) { ON } else { OFF };
					match self.edge_of(i, d) {
						Some(e) => if !self.assign(e, want) { return None; },
						None if want == ON => return None, // pipe points off the grid
						None => {}
					}
				}
			}
		}
		self.queue.extend(0..self.w * self.h);
		// stack of (trail length before the guess, edge, already tried OFF)
		let mut stack: Vec<(usize, usize, bool)> = Vec::new();
		let mut ok = true;

		loop {
			if ok {
				ok = self.propagate();
			}
			if ok {
				match self.choose() {
					None => return Some(self.to_tiles()),
					Some(e) => {
						stack.push((self.trail.len(), e, false));
						ok = self.assign(e, ON);
						continue;
					}
				}
			}
			// backtrack to the most recent guess that still has an alternative
			loop {
				let (len, e, tried_off) = stack.pop()?;
				self.queue.clear();
				self.undo_to(len);
				if !tried_off {
					stack.push((len, e, true));
					ok = self.assign(e, OFF);
					break;
				}
			}
		}
	}

	fn to_tiles(&self) -> Vec<Vec<Tile>> {
		(0..self.h).map(|r| (0..self.w).map(|c| {
			let i = r * self.w + c;
			if !self.open[i] {
				return Tile::Obstruction;
			}
			let dirs: Vec<Dir> = Dir::ALL.into_iter()
				.filter(|&d| self.edge_of(i, d).is_some_and(|e| self.edge[e] == ON))
				.collect();
			fix_damaged(dirs[0], dirs[1])
		}).collect()).collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
    fn test_add_pos() {
		assert_eq!(((0, 0) + Dir::Down).unwrap(), (1, 0));
		assert_eq!(((0, 0) + Dir::Right).unwrap(), (0, 1));
		assert_eq!(((1, 1) + Dir::Left).unwrap(), (1, 0));
		assert_eq!(((1, 1) + Dir::Right).unwrap(), (1, 2));
	}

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
}

