use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Add;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Copy)]
enum Area {
	Path,
	Crystal,
	Robot,
	Shelter
}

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
type BroadcastState = Vec<Pos>;

impl Add<Dir> for Pos {
	type Output = Option<Pos>;

	fn add(self, dir: Dir) -> Self::Output {
		let (dr, dc) = dir.delta();
		Some((self.0.checked_add_signed(dr)?, self.1.checked_add_signed(dc)?))
	}
}

type Region = HashMap<Pos, Area>;

fn read_region(input: &str) -> Region {
	input
	.lines()
	.enumerate()
	.flat_map(|(row_n, row)| {
		row
		.chars()
		.enumerate()
		.map(move |(col_n, c)| {
			let area = match c {
				'.' => Area::Path,
            	'#' => Area::Crystal,
            	'@' => Area::Robot,
            	'S' => Area::Shelter,
				_ => panic!("Unrecognized grid character {}!!", c)
			};
			((row_n, col_n), area)
		})
	})
	.collect()
}

fn neighbors(p: Pos, region: &Region) -> Vec<Pos> {
	//println!("Getting neighbors for {:?}", p);
	let mut ns: Vec<Pos> = Vec::new();
	for d in [Dir::N, Dir::S, Dir::E, Dir::W] {
		if let Some(np) = p + d {
			//println!("\tChecking {:?}", np);
			if matches!(region.get(&np), Some(Area::Path) | Some(Area::Shelter)) {
				//println!("\tOkay");
				ns.push(np);
			}
		}
	}
	//println!("\t{:?}", ns);
	ns
}

fn get_possible_moves(b: &BroadcastState, region: &Region) -> HashSet<Dir> {
	let mut ms: HashSet<Dir> = HashSet::new();
	for s in b {
		//println!("For position {:?}...", s);
		for d in [Dir::N, Dir::S, Dir::E, Dir::W] {
			//println!("\t...checking move {:?}", d);
			if let Some(mp) = *s + d {
				//println!("\t...got Some({:?}) which is {:?}", mp, region.get(&mp));
				if matches!(region.get(&mp), Some(Area::Path) | Some(Area::Shelter) | Some(Area::Robot)) {
					//println!("\t...good.");
					ms.insert(d);
				}
			}
		}
	}
	ms
}

fn checked_move(p: &Pos, d: &Dir, region: &Region) -> Pos {
	// we assume this is already a valid move because it came
	// from get_possible_moves
	let np = (*p + *d).unwrap();
	// if we'd go into a crystal stay put
	if matches!(region.get(&np), Some(Area::Crystal)) {
		*p
	} else {
		np
	}
}

fn move_broadcast_state(b: &BroadcastState, d: &Dir, r: &Region) -> BroadcastState {
	let mut mb: BroadcastState = Vec::new();
	for s in b {
		let ms = checked_move(s, d, r);
		mb.push(ms);
	}
	mb
}

fn broadcast_goal(b: &BroadcastState, region: &Region) -> bool {
	b
	.iter()
	.all(|p| matches!(region.get(&p), Some(Area::Shelter)))
}

fn broadcast_neighbors(b: &BroadcastState, r: &Region) -> Vec<BroadcastState> {
	let mut nbs: Vec<BroadcastState> = Vec::new();
	let pm: HashSet<Dir> = get_possible_moves(b, r);
	
	for d in pm {
		let nb = move_broadcast_state(b, &d, r);
		if nb != *b {
				nbs.push(nb);
		}
	}
	nbs
}

fn shortest_to_shelter(start: Pos, region: &Region) -> Option<usize> {
	let mut seen: HashSet<Pos> = HashSet::from([start]);
    let mut q: VecDeque<(Pos, usize)> = VecDeque::from([(start, 0)]);

	while let Some((p, dist)) = q.pop_front() {
        if matches!(region.get(&p), Some(Area::Shelter)) {
            return Some(dist);
        }
        for n in neighbors(p, region) {
            if seen.insert(n) { // false if already seen
                q.push_back((n, dist + 1));
            }
        }
    }
    None // no reachable shelter
}

fn _broadcast_shortest_to_shelter(start: &BroadcastState, region: &Region) -> Option<usize> {
	let mut seen: HashSet<BroadcastState> = HashSet::from([start.clone()]);
    let mut q: VecDeque<(BroadcastState, usize)> = VecDeque::from([(start.clone(), 0)]);

	while let Some((bs, dist)) = q.pop_front() {
		//println!("Popped state {:?} at distance {}", bs, dist);
		if broadcast_goal(&bs, region) {
            return Some(dist);
        }
        for nb in broadcast_neighbors(&bs, region) {
            if seen.insert(nb.clone()) { // false if already seen
                q.push_back((nb, dist + 1));
            }
        }
    }
    None // no reachable shelter
}

// get distance from every walkable cell to the nearest shelter (multi-source BFS)
// for our heuristic function
fn shelter_dist(region: &Region) -> HashMap<Pos, usize> {
    let walkable = |p: &Pos| matches!(
        region.get(p),
        Some(Area::Path) | Some(Area::Shelter) | Some(Area::Robot)
    );
    let mut dist: HashMap<Pos, usize> = HashMap::new();
    let mut q: VecDeque<Pos> = VecDeque::new();
	// start walking from the shelters
	for (p, a) in region {
        if matches!(a, Area::Shelter) {
            dist.insert(*p, 0);
            q.push_back(*p);
        }
    }
    while let Some(p) = q.pop_front() {
        let d = dist[&p];
        for dir in [Dir::N, Dir::S, Dir::E, Dir::W] {
            if let Some(np) = p + dir {
                if walkable(&np) && !dist.contains_key(&np) {
                    dist.insert(np, d + 1);
                    q.push_back(np);
                }
            }
        }
    }
    dist
}

fn broadcast_astar(start: &BroadcastState, region: &Region) -> Option<usize> {
    let hd = shelter_dist(region);
    // None if some robot can never reach a shelter
	// otherwise our heuristic is the max distance of any robot
	// to its shelter at their current positions
    let h = |b: &BroadcastState| -> Option<usize> {
        b.iter().map(|p| hd.get(p).copied()).collect::<Option<Vec<_>>>()
            .map(|v| v.into_iter().max().unwrap_or(0))
    };

    let mut start = start.clone();
    start.sort_unstable();
    start.dedup();

    let mut best: HashMap<BroadcastState, usize> = HashMap::from([(start.clone(), 0)]);
    let mut heap = BinaryHeap::new();
	// Reverse((priority = d + h, distance = d, state))
    heap.push(Reverse((h(&start)?, 0usize, start)));

    while let Some(Reverse((_, g, bs))) = heap.pop() {
        if best.get(&bs).is_some_and(|&b| g > b) {
            continue; // stale entry
        }
        if broadcast_goal(&bs, region) {
            return Some(g);
        }
        for mut nb in broadcast_neighbors(&bs, region) {
            nb.sort_unstable();
            nb.dedup();
            let ng = g + 1;
            if best.get(&nb).is_none_or(|&b| ng < b) {
                if let Some(hn) = h(&nb) {
                    best.insert(nb.clone(), ng);
                    heap.push(Reverse((ng + hn, ng, nb)));
                }
            }
        }
    }
    None
}

fn get_starts(r: &Region) -> Vec<Pos> {
	r
	.iter()
	.filter(|(_, a)| matches!(a, Area::Robot))
	.map(|(p, _)| *p)
	.collect()
}

#[aoc_generator(day10)]
fn input_generator(input: &str) -> Result<Vec<Region>> {
	Ok(input.split("\n\n")
	.map(|r| read_region(r))
	.collect())
}

#[aoc(day10, part1)]
fn part1(input: &Vec<Region>) -> usize {
	let regions = input.clone();
	
	let mut r_prod = 1;
	for r in &regions {
    	let region_sum: usize = get_starts(r)
        	.into_iter()
        	.filter_map(|s| shortest_to_shelter(s, r))
        	.sum();
    	//println!("{}", region_sum);
    	r_prod *= region_sum;
	}
	r_prod
}

#[aoc(day10, part2)]
fn part2(input: &Vec<Region>) -> usize {
	let regions = input.clone();
	
	let mut r_prod = 1;
	for r in &regions {
    	let start: BroadcastState = get_starts(r);
		let dist = broadcast_astar(&start, r);
		println!("{}", dist.unwrap());
    	r_prod *= dist.unwrap();
	}
	r_prod
}

#[cfg(test)]
mod tests {
    use crate::day10::{BroadcastState, broadcast_neighbors, input_generator};

    #[test]
    fn test_neighbors() {
		let b: BroadcastState = vec![(2, 1), (1, 14), (2, 11)];
		let regions = input_generator(
			"###################\n\
			#@#...#@....#@....#\n\
			#.#.#.#.###.#.#####\n\
			#...#.#.#.#.#.#...#\n\
			#.#####.#.#.#.#.#.#\n\
			#....S#...#S#...#S#\n\
			###################")
			.unwrap();
		let region = &regions[0];
		println!("{:?}", broadcast_neighbors(&b, &region));
		assert!(false);
    }

}


// Popped state [(1, 1), (1, 17), (1, 11)] at distance 4
// Popped state [(2, 1), (1, 17), (2, 11)] at distance 5
// Popped state [(2, 1), (1, 16), (2, 11)] at distance 6
// Popped state [(2, 1), (1, 15), (2, 11)] at distance 7
// Popped state [(2, 1), (1, 14), (2, 11)] at distance 8

// Popped state [(2, 1), (1, 14), (2, 11)] at distance 8