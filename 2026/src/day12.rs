use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::{BinaryHeap, HashMap, VecDeque};
use itertools::Itertools;
use std::cmp::Reverse;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
	Wall,
	Space
}

#[derive(Debug, Clone)]
struct Room {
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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
enum Side { L, R, T, B }

// idx = which atomic piece along that side
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
struct Port { side: Side, idx: u64 }

const INF: u64 = u64::MAX;

struct Summary {
    ports: Vec<Port>,
    dist: Vec<Vec<u64>>, // dist[i][j] between ports[i] and ports[j]; INF if none
}

// indexed by the map name and the level
type Summaries = HashMap<(char, usize), Summary>;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Node { row: usize, col: usize, port: Port }

struct Graph {
    ids: HashMap<Node, usize>,
    nodes: Vec<Node>,              // id -> Node
    adj: Vec<Vec<(usize, u64)>>,   // id -> (neighbor id, cost)
}

impl Graph {
    fn new() -> Self {
        Graph { ids: HashMap::new(), nodes: Vec::new(), adj: Vec::new() }
    }

    fn id(&mut self, n: Node) -> usize {
        if let Some(&i) = self.ids.get(&n) { return i; }
        let i = self.nodes.len();
        self.ids.insert(n, i);
        self.nodes.push(n);
        self.adj.push(Vec::new());
        i
    }

    fn edge(&mut self, a: usize, b: usize, w: u64) {
        self.adj[a].push((b, w));
        self.adj[b].push((a, w));
    }

    fn dijkstra(&self, src: usize) -> Vec<u64> {
        let mut dist = vec![INF; self.nodes.len()];
        let mut heap = BinaryHeap::new();
        dist[src] = 0;
        heap.push(Reverse((0u64, src)));
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] { continue; }
            for &(v, w) in &self.adj[u] {
                let nd = d + w;
                if nd < dist[v] {
                    dist[v] = nd;
                    heap.push(Reverse((nd, v)));
                }
            }
        }
        dist
    }
}

// drop ports that cannot reach any other port
fn prune(ports: Vec<Port>, dist: Vec<Vec<u64>>) -> Summary {
    let keep: Vec<usize> = (0..ports.len())
        .filter(|&i| (0..ports.len()).any(|j| j != i && dist[i][j] != INF))
        .collect();
    Summary {
        ports: keep.iter().map(|&i| ports[i]).collect(),
        dist: keep.iter().map(|&i| keep.iter().map(|&j| dist[i][j]).collect()).collect(),
    }
}

// level 0: BFS between the four center cells of a mundane grid
fn level0(grid: &[Vec<Tile>]) -> Summary {
    let (rows, cols) = (grid.len(), grid[0].len());
    let cells = [
        (Side::L, (rows / 2, 0)),
        (Side::R, (rows / 2, cols - 1)),
        (Side::T, (0, cols / 2)),
        (Side::B, (rows - 1, cols / 2)),
    ];
    let bfs = |s: (usize, usize)| {
        let mut d = vec![vec![INF; cols]; rows];
        if grid[s.0][s.1] != Tile::Space { return d; }
        d[s.0][s.1] = 0;
        let mut q = VecDeque::from([s]);
        while let Some((r, c)) = q.pop_front() {
            let mut next = Vec::new();
            if r > 0 { next.push((r - 1, c)); }
            if c > 0 { next.push((r, c - 1)); }
            if r + 1 < rows { next.push((r + 1, c)); }
            if c + 1 < cols { next.push((r, c + 1)); }
            for (nr, nc) in next {
                if grid[nr][nc] == Tile::Space && d[nr][nc] == INF {
                    d[nr][nc] = d[r][c] + 1;
                    q.push_back((nr, nc));
                }
            }
        }
        d
    };
    let ports: Vec<Port> = cells.iter().map(|&(s, _)| Port { side: s, idx: 0 }).collect();
    let dist = cells
        .iter()
        .map(|&(_, a)| {
            let d = bfs(a);
            cells.iter().map(|&(_, b)| d[b.0][b.1]).collect()
        })
        .collect();
    let mut ports_sorted: Vec<(Port, usize)> = ports.iter().copied().zip(0..).collect();
    ports_sorted.sort();
    let order: Vec<usize> = ports_sorted.iter().map(|&(_, i)| i).collect();
    let dist: Vec<Vec<u64>> = dist;
    let dist = order.iter().map(|&i| order.iter().map(|&j| dist[i][j]).collect()).collect();
    prune(ports_sorted.iter().map(|&(p, _)| p).collect(), dist)
}

// Graph of the live ports of all children of a block at `level`, with
// internal edges (child tables) and door edges (cost 1).
// Also returns the block's own boundary ports as (relabeled port, node id).
fn build_graph(rec: &[Vec<char>], level: usize, prev: &Summaries) -> (Graph, Vec<(Port, usize)>) {
    let n = rec.len();
    let span = (n as u64).pow(level as u32 - 1);
    let mut g = Graph::new();

    for r in 0..n {
        for c in 0..n {
            for &p in &prev[&(rec[r][c], level - 1)].ports {
                g.id(Node { row: r, col: c, port: p });
            }
        }
    }

    for r in 0..n {
        for c in 0..n {
            let s = &prev[&(rec[r][c], level - 1)];
            for (i, &p) in s.ports.iter().enumerate() {
                for (j, &q) in s.ports.iter().enumerate().skip(i + 1) {
                    if s.dist[i][j] != INF {
                        let a = g.id(Node { row: r, col: c, port: p });
                        let b = g.id(Node { row: r, col: c, port: q });
                        g.edge(a, b, s.dist[i][j]);
                    }
                }
            }
        }
    }

    for r in 0..n {
        for c in 0..n {
            let ports = prev[&(rec[r][c], level - 1)].ports.clone();
            for p in ports {
                let (nr, nc, facing) = match p.side {
                    Side::R if c + 1 < n => (r, c + 1, Side::L),
                    Side::B if r + 1 < n => (r + 1, c, Side::T),
                    _ => continue,
                };
                let here = Node { row: r, col: c, port: p };
                let there = Node { row: nr, col: nc, port: Port { side: facing, idx: p.idx } };
                if let (Some(&a), Some(&b)) = (g.ids.get(&here), g.ids.get(&there)) {
                    g.edge(a, b, 1);
                }
            }
        }
    }

    let mut boundary: Vec<(Port, usize)> = Vec::new();
    for (id, nd) in g.nodes.iter().enumerate() {
        let port = match nd.port.side {
            Side::L if nd.col == 0 => Some(Port { side: Side::L, idx: nd.row as u64 * span + nd.port.idx }),
            Side::R if nd.col == n - 1 => Some(Port { side: Side::R, idx: nd.row as u64 * span + nd.port.idx }),
            Side::T if nd.row == 0 => Some(Port { side: Side::T, idx: nd.col as u64 * span + nd.port.idx }),
            Side::B if nd.row == n - 1 => Some(Port { side: Side::B, idx: nd.col as u64 * span + nd.port.idx }),
            _ => None,
        };
        if let Some(p) = port { boundary.push((p, id)); }
    }
    boundary.sort();
    (g, boundary)
}

// summary of one room at `level`, from the summaries one level below
fn compose(rec: &[Vec<char>], level: usize, prev: &Summaries) -> Summary {
    let (g, boundary) = build_graph(rec, level, prev);
    let ports: Vec<Port> = boundary.iter().map(|&(p, _)| p).collect();
    let dist: Vec<Vec<u64>> = boundary
        .iter()
        .map(|&(_, src)| {
            let d = g.dijkstra(src);
            boundary.iter().map(|&(_, dst)| d[dst]).collect()
        })
        .collect();
    prune(ports, dist)
}

// shortest path from any left-edge port to any right-edge port of the root block
fn shortest_left_to_right(rec: &[Vec<char>], level: usize, prev: &Summaries) -> Option<u64> {
    let (mut g, boundary) = build_graph(rec, level, prev);
    let src = g.id(Node { row: usize::MAX, col: 0, port: Port { side: Side::L, idx: 0 } });
    let dst = g.id(Node { row: usize::MAX, col: 1, port: Port { side: Side::R, idx: 0 } });
    for &(p, id) in &boundary {
        match p.side {
            Side::L => g.edge(src, id, 0),
            Side::R => g.edge(id, dst, 0),
            _ => {}
        }
    }
    let d = g.dijkstra(src)[dst];
    if d == INF { None } else { Some(d) }
}

// number of recursive expansions after the initial grid; `root` is the room
// whose recursive map is that initial grid
fn solve(input: &Map, root: char, expansions: usize, verbose: bool) -> Option<u64> {
    let mut summaries: Summaries = HashMap::new();
    for (&name, room) in input {
        summaries.insert((name, 0), level0(&room.mundane));
    }
    for level in 1..=expansions {
        let next: Vec<_> = input
            .iter()
            .map(|(&name, room)| ((name, level), compose(&room.recursive, level, &summaries)))
            .collect();
        summaries.extend(next);
        if verbose {
            let mut counts: Vec<_> = input.keys().map(|&n| (n, summaries[&(n, level)].ports.len())).collect();
            counts.sort();
            println!("level {level}: live ports per room {counts:?}");
        }
    }
    shortest_left_to_right(&input[&root].recursive, expansions + 1, &summaries)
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
				recursive: Room::parse_recursive(recursive),
				mundane: Room::parse_mundane(mundane)
			})
		})
		.collect()
	)
}

#[aoc(day12, part1)]
fn part1(input: &Map) -> u64 {
	let (_, r) = input.iter().next().unwrap();
	let (n_rows, n_cols) = (r.mundane.len(), r.mundane[0].len());

	println!("Dealing with rooms of dimension {}x{}", n_rows, n_cols);
	let full_size = n_rows * n_rows.pow(8) * n_rows;
	println!("Full size map after 8 expansions would be {full_size}x{full_size}");

	solve(input, 'T', 8, true).expect("no path from the left edge to the right edge")
}

#[aoc(day12, part2)]
fn part2(_input: &Map) -> i32 {
	10
}

#[cfg(test)]
mod tests {

	#[test]
	fn sample() {
		assert!(true);
    }

}
